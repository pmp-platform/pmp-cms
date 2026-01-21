use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use chrono::Utc;
use serde_json::Value;
use tracing::warn;
use uuid::Uuid;

use crate::domain::{
    Category, CategoryVersion, Entity, EntityType, EntityTypeVersion, EntityVersion,
    Environment, Tag, View, ViewField, ViewFieldQuery, ViewFieldQueryType, ViewOutput,
};
use crate::storage::{QueryParams, Storage};

/// View generator service - executes view field queries and builds output
pub struct ViewGenerator {
    storage: Arc<dyn Storage>,
}

impl ViewGenerator {
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        Self { storage }
    }

    /// Generate output for a view by executing all field queries
    pub async fn generate(&self, view: &View, fields: &[ViewField]) -> Result<ViewOutput, String> {
        let start = Instant::now();
        let sorted_fields = topological_sort(fields)?;
        let mut data: HashMap<String, Value> = HashMap::new();

        for field in sorted_fields {
            match self.execute_field_query(view.tenant_id, &field.query, &data).await {
                Ok(value) => {
                    data.insert(field.key.clone(), value);
                }
                Err(e) => {
                    warn!(
                        "Failed to execute query for field '{}': {}",
                        field.key, e
                    );
                    data.insert(field.key.clone(), Value::Null);
                }
            }
        }

        let generation_ms = start.elapsed().as_millis() as u64;

        let mut output = ViewOutput::new(view.tenant_id, view.id);
        output.data = data;
        output.generation_ms = generation_ms;
        output.generated_at = Utc::now();

        Ok(output)
    }

    /// Execute a single field query
    async fn execute_field_query(
        &self,
        tenant_id: Uuid,
        query: &ViewFieldQuery,
        _context: &HashMap<String, Value>,
    ) -> Result<Value, String> {
        match query.query_type {
            ViewFieldQueryType::Entities => self.query_entities(tenant_id, query).await,
            ViewFieldQueryType::Categories => self.query_categories(tenant_id, query).await,
            ViewFieldQueryType::SingleEntity => self.query_single_entity(tenant_id, query).await,
            ViewFieldQueryType::SingleCategory => self.query_single_category(tenant_id, query).await,
            ViewFieldQueryType::Static => Ok(query.static_value.clone().unwrap_or(Value::Null)),
        }
    }

    async fn query_entities(&self, tenant_id: Uuid, query: &ViewFieldQuery) -> Result<Value, String> {
        let entities = self.load_entities(tenant_id).await?;
        let entity_versions = self.load_entity_versions(tenant_id).await?;
        let entity_types = self.load_entity_types(tenant_id).await?;
        let entity_type_versions = self.load_entity_type_versions(tenant_id).await?;
        let categories = self.load_categories(tenant_id).await?;
        let category_versions = self.load_category_versions(tenant_id).await?;
        let tags = self.load_tags(tenant_id).await?;
        let environment_map = self.load_environment_map(tenant_id, query).await?;

        let latest_versions = get_latest_versions(&entity_versions);
        let mut results: Vec<Value> = Vec::new();

        for entity in &entities {
            let version = match latest_versions.get(&entity.id) {
                Some(v) => v,
                None => continue,
            };

            if !filter_entity(
                entity,
                version,
                query,
                &entity_types,
                &entity_type_versions,
                &categories,
                &category_versions,
                &tags,
                &environment_map,
            ) {
                continue;
            }

            let entity_json = build_entity_json(entity, version, query.include_data.unwrap_or(true));
            results.push(entity_json);
        }

        sort_results(&mut results, query);

        if let Some(offset) = query.offset {
            if offset < results.len() {
                results = results[offset..].to_vec();
            } else {
                results.clear();
            }
        }

        if let Some(limit) = query.limit {
            results.truncate(limit);
        }

        Ok(Value::Array(results))
    }

    async fn query_categories(&self, tenant_id: Uuid, query: &ViewFieldQuery) -> Result<Value, String> {
        let categories = self.load_categories(tenant_id).await?;
        let category_versions = self.load_category_versions(tenant_id).await?;
        let environment_map = self.load_environment_map(tenant_id, query).await?;

        let latest_versions = get_latest_category_versions(&category_versions);
        let mut results: Vec<Value> = Vec::new();

        for category in &categories {
            let version = match latest_versions.get(&category.id) {
                Some(v) => v,
                None => continue,
            };

            if !filter_category(version, query, &environment_map) {
                continue;
            }

            let cat_json = build_category_json(category, version, query.include_data.unwrap_or(true));
            results.push(cat_json);
        }

        sort_results(&mut results, query);

        if let Some(offset) = query.offset {
            if offset < results.len() {
                results = results[offset..].to_vec();
            } else {
                results.clear();
            }
        }

        if let Some(limit) = query.limit {
            results.truncate(limit);
        }

        Ok(Value::Array(results))
    }

    async fn query_single_entity(&self, tenant_id: Uuid, query: &ViewFieldQuery) -> Result<Value, String> {
        let id_str = query.id.as_ref().ok_or("Missing id for single entity query")?;
        let entity = self.find_entity_by_id_or_external(tenant_id, id_str).await?;

        match entity {
            Some((entity, version)) => {
                Ok(build_entity_json(&entity, &version, query.include_data.unwrap_or(true)))
            }
            None => Ok(Value::Null),
        }
    }

    async fn query_single_category(
        &self,
        tenant_id: Uuid,
        query: &ViewFieldQuery,
    ) -> Result<Value, String> {
        let id_str = query.id.as_ref().ok_or("Missing id for single category query")?;
        let category = self.find_category_by_id_or_external(tenant_id, id_str).await?;

        match category {
            Some((category, version)) => {
                Ok(build_category_json(&category, &version, query.include_data.unwrap_or(true)))
            }
            None => Ok(Value::Null),
        }
    }

    async fn find_entity_by_id_or_external(
        &self,
        tenant_id: Uuid,
        id_str: &str,
    ) -> Result<Option<(Entity, EntityVersion)>, String> {
        let entities = self.load_entities(tenant_id).await?;
        let entity_versions = self.load_entity_versions(tenant_id).await?;

        let entity = if let Ok(uuid) = Uuid::parse_str(id_str) {
            entities.into_iter().find(|e| e.id == uuid)
        } else {
            entities.into_iter().find(|e| e.external_id == id_str)
        };

        if let Some(entity) = entity {
            let version = entity_versions
                .into_iter()
                .filter(|v| v.entity_id == entity.id)
                .max_by_key(|v| v.version);

            if let Some(version) = version {
                return Ok(Some((entity, version)));
            }
        }

        Ok(None)
    }

    async fn find_category_by_id_or_external(
        &self,
        tenant_id: Uuid,
        id_str: &str,
    ) -> Result<Option<(Category, CategoryVersion)>, String> {
        let categories = self.load_categories(tenant_id).await?;
        let category_versions = self.load_category_versions(tenant_id).await?;

        let category = if let Ok(uuid) = Uuid::parse_str(id_str) {
            categories.into_iter().find(|c| c.id == uuid)
        } else {
            categories.into_iter().find(|c| c.external_id == id_str)
        };

        if let Some(category) = category {
            let version = category_versions
                .into_iter()
                .filter(|v| v.category_id == category.id)
                .max_by_key(|v| v.version);

            if let Some(version) = version {
                return Ok(Some((category, version)));
            }
        }

        Ok(None)
    }

    async fn load_entities(&self, tenant_id: Uuid) -> Result<Vec<Entity>, String> {
        let values = self
            .storage
            .list(Entity::collection_name(), &QueryParams::default())
            .await
            .map_err(|e| format!("Failed to load entities: {}", e))?;

        Ok(values
            .into_iter()
            .filter_map(|v| serde_json::from_value::<Entity>(v).ok())
            .filter(|e| e.tenant_id == tenant_id)
            .collect())
    }

    async fn load_entity_versions(&self, tenant_id: Uuid) -> Result<Vec<EntityVersion>, String> {
        let values = self
            .storage
            .list(EntityVersion::collection_name(), &QueryParams::default())
            .await
            .map_err(|e| format!("Failed to load entity versions: {}", e))?;

        Ok(values
            .into_iter()
            .filter_map(|v| serde_json::from_value::<EntityVersion>(v).ok())
            .filter(|v| v.tenant_id == tenant_id)
            .collect())
    }

    async fn load_entity_types(&self, tenant_id: Uuid) -> Result<Vec<EntityType>, String> {
        let values = self
            .storage
            .list(EntityType::collection_name(), &QueryParams::default())
            .await
            .map_err(|e| format!("Failed to load entity types: {}", e))?;

        Ok(values
            .into_iter()
            .filter_map(|v| serde_json::from_value::<EntityType>(v).ok())
            .filter(|e| e.tenant_id == tenant_id)
            .collect())
    }

    async fn load_entity_type_versions(
        &self,
        tenant_id: Uuid,
    ) -> Result<Vec<EntityTypeVersion>, String> {
        let values = self
            .storage
            .list(EntityTypeVersion::collection_name(), &QueryParams::default())
            .await
            .map_err(|e| format!("Failed to load entity type versions: {}", e))?;

        Ok(values
            .into_iter()
            .filter_map(|v| serde_json::from_value::<EntityTypeVersion>(v).ok())
            .filter(|v| v.tenant_id == tenant_id)
            .collect())
    }

    async fn load_categories(&self, tenant_id: Uuid) -> Result<Vec<Category>, String> {
        let values = self
            .storage
            .list(Category::collection_name(), &QueryParams::default())
            .await
            .map_err(|e| format!("Failed to load categories: {}", e))?;

        Ok(values
            .into_iter()
            .filter_map(|v| serde_json::from_value::<Category>(v).ok())
            .filter(|c| c.tenant_id == tenant_id)
            .collect())
    }

    async fn load_category_versions(&self, tenant_id: Uuid) -> Result<Vec<CategoryVersion>, String> {
        let values = self
            .storage
            .list(CategoryVersion::collection_name(), &QueryParams::default())
            .await
            .map_err(|e| format!("Failed to load category versions: {}", e))?;

        Ok(values
            .into_iter()
            .filter_map(|v| serde_json::from_value::<CategoryVersion>(v).ok())
            .filter(|v| v.tenant_id == tenant_id)
            .collect())
    }

    async fn load_tags(&self, tenant_id: Uuid) -> Result<Vec<Tag>, String> {
        let values = self
            .storage
            .list(Tag::collection_name(), &QueryParams::default())
            .await
            .map_err(|e| format!("Failed to load tags: {}", e))?;

        Ok(values
            .into_iter()
            .filter_map(|v| serde_json::from_value::<Tag>(v).ok())
            .filter(|t| t.tenant_id == tenant_id)
            .collect())
    }

    async fn load_environment_map(
        &self,
        tenant_id: Uuid,
        query: &ViewFieldQuery,
    ) -> Result<HashMap<String, Uuid>, String> {
        if query.environment_external_id.is_none() {
            return Ok(HashMap::new());
        }

        let values = self
            .storage
            .list(Environment::collection_name(), &QueryParams::default())
            .await
            .map_err(|e| format!("Failed to load environments: {}", e))?;

        let envs: Vec<Environment> = values
            .into_iter()
            .filter_map(|v| serde_json::from_value::<Environment>(v).ok())
            .filter(|e| e.tenant_id == tenant_id)
            .collect();

        let mut map = HashMap::new();

        for env in envs {
            map.insert(env.external_id.clone(), env.id);
        }

        Ok(map)
    }
}

/// Topologically sort fields by their dependencies
fn topological_sort(fields: &[ViewField]) -> Result<Vec<&ViewField>, String> {
    let mut result: Vec<&ViewField> = Vec::new();
    let mut visited: HashSet<String> = HashSet::new();
    let mut visiting: HashSet<String> = HashSet::new();

    let field_map: HashMap<&str, &ViewField> = fields
        .iter()
        .map(|f| (f.key.as_str(), f))
        .collect();

    fn visit<'a>(
        key: &str,
        field_map: &HashMap<&str, &'a ViewField>,
        visited: &mut HashSet<String>,
        visiting: &mut HashSet<String>,
        result: &mut Vec<&'a ViewField>,
    ) -> Result<(), String> {
        if visited.contains(key) {
            return Ok(());
        }

        if visiting.contains(key) {
            return Err(format!("Circular dependency detected at field '{}'", key));
        }

        let field = match field_map.get(key) {
            Some(f) => *f,
            None => return Err(format!("Unknown field dependency: '{}'", key)),
        };

        visiting.insert(key.to_string());

        for dep in &field.depends_on {
            visit(dep, field_map, visited, visiting, result)?;
        }

        visiting.remove(key);
        visited.insert(key.to_string());
        result.push(field);

        Ok(())
    }

    // Sort by order first, then process
    let mut ordered_fields: Vec<&ViewField> = fields.iter().collect();
    ordered_fields.sort_by_key(|f| f.order);

    for field in ordered_fields {
        visit(&field.key, &field_map, &mut visited, &mut visiting, &mut result)?;
    }

    Ok(result)
}

fn get_latest_versions(versions: &[EntityVersion]) -> HashMap<Uuid, &EntityVersion> {
    let mut latest: HashMap<Uuid, &EntityVersion> = HashMap::new();

    for version in versions {
        let entry = latest.entry(version.entity_id).or_insert(version);

        if version.version > entry.version {
            *entry = version;
        }
    }

    latest
}

fn get_latest_category_versions(versions: &[CategoryVersion]) -> HashMap<Uuid, &CategoryVersion> {
    let mut latest: HashMap<Uuid, &CategoryVersion> = HashMap::new();

    for version in versions {
        let entry = latest.entry(version.category_id).or_insert(version);

        if version.version > entry.version {
            *entry = version;
        }
    }

    latest
}

#[allow(clippy::too_many_arguments)]
fn filter_entity(
    entity: &Entity,
    version: &EntityVersion,
    query: &ViewFieldQuery,
    entity_types: &[EntityType],
    _entity_type_versions: &[EntityTypeVersion],
    categories: &[Category],
    _category_versions: &[CategoryVersion],
    tags: &[Tag],
    environment_map: &HashMap<String, Uuid>,
) -> bool {
    // Filter by status
    if let Some(ref status) = query.status {
        if &version.status != status {
            return false;
        }
    }

    // Filter by entity type external_ids
    if let Some(ref type_ids) = query.entity_type_external_ids {
        let entity_type = entity_types.iter().find(|t| t.id == entity.entity_type_id);

        if let Some(et) = entity_type {
            if !type_ids.contains(&et.external_id) {
                return false;
            }
        } else {
            return false;
        }
    }

    // Filter by category external_ids
    if let Some(ref cat_ids) = query.category_external_ids {
        let has_matching_category = version.category_ids.iter().any(|cat_id| {
            categories.iter().any(|c| {
                c.id == *cat_id && cat_ids.contains(&c.external_id)
            })
        });

        if !has_matching_category {
            return false;
        }
    }

    // Filter by tag external_ids
    if let Some(ref tag_ids) = query.tag_external_ids {
        let has_matching_tag = version.tag_ids.iter().any(|tag_id| {
            tags.iter().any(|t| t.id == *tag_id && tag_ids.contains(&t.external_id))
        });

        if !has_matching_tag {
            return false;
        }
    }

    // Filter by environment
    if let Some(ref env_ext_id) = query.environment_external_id {
        if let Some(env_id) = environment_map.get(env_ext_id) {
            if !version.environment_ids.contains(env_id) {
                return false;
            }
        } else {
            return false;
        }
    }

    true
}

fn filter_category(
    version: &CategoryVersion,
    query: &ViewFieldQuery,
    environment_map: &HashMap<String, Uuid>,
) -> bool {
    // Filter by environment
    if let Some(ref env_ext_id) = query.environment_external_id {
        if let Some(env_id) = environment_map.get(env_ext_id) {
            if !version.environment_ids.contains(env_id) {
                return false;
            }
        } else {
            return false;
        }
    }

    true
}

fn build_entity_json(entity: &Entity, version: &EntityVersion, include_data: bool) -> Value {
    let mut obj = serde_json::json!({
        "id": entity.id,
        "external_id": entity.external_id,
        "entity_type_id": entity.entity_type_id,
        "version": version.version,
        "status": version.status,
        "category_ids": version.category_ids,
        "tag_ids": version.tag_ids,
        "created_at": entity.created_at,
        "updated_at": entity.updated_at,
    });

    if include_data {
        obj["data"] = version.data.clone();
    }

    if let Some(published_at) = version.published_at {
        obj["published_at"] = serde_json::to_value(published_at).unwrap_or(Value::Null);
    }

    obj
}

fn build_category_json(category: &Category, version: &CategoryVersion, include_data: bool) -> Value {
    let mut obj = serde_json::json!({
        "id": category.id,
        "external_id": category.external_id,
        "version": version.version,
        "name": version.name,
        "slug": version.slug,
        "created_at": category.created_at,
        "updated_at": category.updated_at,
    });

    if include_data {
        if let Some(ref desc) = version.description {
            obj["description"] = Value::String(desc.clone());
        }

        if let Some(parent_id) = version.parent_id {
            obj["parent_id"] = serde_json::to_value(parent_id).unwrap_or(Value::Null);
        }
    }

    obj
}

fn sort_results(results: &mut [Value], query: &ViewFieldQuery) {
    if let Some(ref order_by) = query.order_by {
        let desc = matches!(
            query.order_direction,
            Some(crate::domain::OrderDirection::Desc)
        );

        results.sort_by(|a, b| {
            let val_a = get_nested_value(a, order_by);
            let val_b = get_nested_value(b, order_by);

            let cmp = compare_values(&val_a, &val_b);

            if desc {
                cmp.reverse()
            } else {
                cmp
            }
        });
    }
}

fn get_nested_value<'a>(obj: &'a Value, path: &str) -> Option<&'a Value> {
    let parts: Vec<&str> = path.split('.').collect();
    let mut current = obj;

    for part in parts {
        current = match current.get(part) {
            Some(v) => v,
            None => return None,
        };
    }

    Some(current)
}

fn compare_values(a: &Option<&Value>, b: &Option<&Value>) -> std::cmp::Ordering {
    use std::cmp::Ordering;

    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(va), Some(vb)) => {
            if let (Some(sa), Some(sb)) = (va.as_str(), vb.as_str()) {
                return sa.cmp(sb);
            }

            if let (Some(na), Some(nb)) = (va.as_f64(), vb.as_f64()) {
                return na.partial_cmp(&nb).unwrap_or(Ordering::Equal);
            }

            if let (Some(ia), Some(ib)) = (va.as_i64(), vb.as_i64()) {
                return ia.cmp(&ib);
            }

            Ordering::Equal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topological_sort_simple() {
        let tenant_id = Uuid::new_v4();
        let view_id = Uuid::new_v4();

        let fields = vec![
            ViewField {
                key: "a".to_string(),
                depends_on: vec![],
                ..ViewField::new(tenant_id, view_id, "a".to_string(), "A".to_string())
            },
            ViewField {
                key: "b".to_string(),
                depends_on: vec!["a".to_string()],
                ..ViewField::new(tenant_id, view_id, "b".to_string(), "B".to_string())
            },
            ViewField {
                key: "c".to_string(),
                depends_on: vec!["b".to_string()],
                ..ViewField::new(tenant_id, view_id, "c".to_string(), "C".to_string())
            },
        ];

        let sorted = topological_sort(&fields).unwrap();
        let keys: Vec<&str> = sorted.iter().map(|f| f.key.as_str()).collect();

        // a must come before b, b must come before c
        let pos_a = keys.iter().position(|&k| k == "a").unwrap();
        let pos_b = keys.iter().position(|&k| k == "b").unwrap();
        let pos_c = keys.iter().position(|&k| k == "c").unwrap();

        assert!(pos_a < pos_b);
        assert!(pos_b < pos_c);
    }

    #[test]
    fn test_topological_sort_circular() {
        let tenant_id = Uuid::new_v4();
        let view_id = Uuid::new_v4();

        let fields = vec![
            ViewField {
                key: "a".to_string(),
                depends_on: vec!["b".to_string()],
                ..ViewField::new(tenant_id, view_id, "a".to_string(), "A".to_string())
            },
            ViewField {
                key: "b".to_string(),
                depends_on: vec!["a".to_string()],
                ..ViewField::new(tenant_id, view_id, "b".to_string(), "B".to_string())
            },
        ];

        let result = topological_sort(&fields);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_nested_value() {
        let obj = serde_json::json!({
            "data": {
                "title": "Hello",
                "nested": {
                    "value": 42
                }
            },
            "name": "Test"
        });

        assert_eq!(
            get_nested_value(&obj, "name"),
            Some(&Value::String("Test".to_string()))
        );
        assert_eq!(
            get_nested_value(&obj, "data.title"),
            Some(&Value::String("Hello".to_string()))
        );
        assert_eq!(
            get_nested_value(&obj, "data.nested.value"),
            Some(&serde_json::json!(42))
        );
        assert_eq!(get_nested_value(&obj, "nonexistent"), None);
    }

    #[test]
    fn test_compare_values() {
        use std::cmp::Ordering;

        let a = serde_json::json!("apple");
        let b = serde_json::json!("banana");

        assert_eq!(compare_values(&Some(&a), &Some(&b)), Ordering::Less);
        assert_eq!(compare_values(&Some(&b), &Some(&a)), Ordering::Greater);
        assert_eq!(compare_values(&None, &Some(&a)), Ordering::Less);
        assert_eq!(compare_values(&Some(&a), &None), Ordering::Greater);

        let n1 = serde_json::json!(10);
        let n2 = serde_json::json!(20);

        assert_eq!(compare_values(&Some(&n1), &Some(&n2)), Ordering::Less);
    }
}
