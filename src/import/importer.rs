use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use argon2::{
    password_hash::{rand_core::OsRng, SaltString},
    Argon2, PasswordHasher,
};
use uuid::Uuid;

use super::data::{
    CategoryImport, EntityImport, EntityTypeImport, EnvironmentImport, ImportData, RelationImport,
    RoleImport, TagImport, TenantImport, UserGroupImport, UserImport,
};
use crate::domain::{
    Category, CategoryVersion, Entity, EntityType, EntityTypeRelation, EntityTypeVersion,
    EntityVersion, Environment, ResourcePermissions, Role, Tag, Tenant, User, UserGroup,
};
use crate::error::{AppError, AppResult};
use crate::storage::{Storage, StorageExt, StorageResolver};
use crate::validation::validate_external_id;

/// Context for resolving external_id references during import
struct ImportContext {
    tenant_id: Uuid,
    environments: HashMap<String, Uuid>,
    roles: HashMap<String, Uuid>,
    groups: HashMap<String, Uuid>,
    users: HashMap<String, Uuid>,
    tags: HashMap<String, Uuid>,
    categories: HashMap<String, Uuid>,
    entity_types: HashMap<String, Uuid>,
}

impl ImportContext {
    fn new(tenant_id: Uuid) -> Self {
        Self {
            tenant_id,
            environments: HashMap::new(),
            roles: HashMap::new(),
            groups: HashMap::new(),
            users: HashMap::new(),
            tags: HashMap::new(),
            categories: HashMap::new(),
            entity_types: HashMap::new(),
        }
    }
}

pub struct Importer {
    storage: Arc<dyn Storage>,
}

impl Importer {
    pub fn new(resolver: &StorageResolver) -> AppResult<Self> {
        let storage = resolver.default_storage()?;
        Ok(Self { storage })
    }

    /// Import data from one or more YAML files
    pub async fn import_files(&self, paths: &[&Path]) -> AppResult<ImportStats> {
        let mut stats = ImportStats::default();

        for path in paths {
            let data = self.load_yaml_file(path)?;
            let file_stats = self.import_data(&data).await?;
            stats.merge(file_stats);
        }

        Ok(stats)
    }

    fn load_yaml_file(&self, path: &Path) -> AppResult<ImportData> {
        let content = std::fs::read_to_string(path).map_err(|e| {
            AppError::Validation(format!("Failed to read file {}: {}", path.display(), e))
        })?;

        serde_yaml::from_str(&content).map_err(|e| {
            AppError::Validation(format!("Failed to parse YAML {}: {}", path.display(), e))
        })
    }

    /// Import all data from an ImportData structure
    pub async fn import_data(&self, data: &ImportData) -> AppResult<ImportStats> {
        let mut stats = ImportStats::default();

        for tenant_import in &data.tenants {
            let tenant_stats = self.import_tenant(tenant_import).await?;
            stats.merge(tenant_stats);
        }

        Ok(stats)
    }

    async fn import_tenant(&self, import: &TenantImport) -> AppResult<ImportStats> {
        let mut stats = ImportStats::default();

        validate_external_id(&import.external_id)?;

        let tenant = self.create_tenant(import).await?;
        stats.tenants += 1;

        let mut ctx = ImportContext::new(tenant.id);

        stats.environments += self.import_environments(&ctx, &import.environments).await?;
        self.populate_environment_map(&mut ctx).await?;

        stats.roles += self.import_roles(&ctx, &import.roles).await?;
        self.populate_role_map(&mut ctx).await?;

        stats.groups += self.import_groups(&ctx, &import.groups).await?;
        self.populate_group_map(&mut ctx).await?;

        stats.users += self.import_users(&ctx, &import.users).await?;
        self.populate_user_map(&mut ctx).await?;

        stats.tags += self.import_tags(&ctx, &import.tags).await?;
        self.populate_tag_map(&mut ctx).await?;

        stats.categories += self.import_categories(&ctx, &import.categories).await?;
        self.populate_category_map(&mut ctx).await?;

        stats.entity_types += self.import_entity_types(&ctx, &import.entity_types).await?;
        self.populate_entity_type_map(&mut ctx).await?;

        stats.entities += self.import_entities(&ctx, &import.entities).await?;

        Ok(stats)
    }

    async fn create_tenant(&self, import: &TenantImport) -> AppResult<Tenant> {
        let mut tenant = Tenant::new(import.name.clone());
        tenant.external_id = import.external_id.clone();
        tenant.description = import.description.clone();

        self.storage
            .create_typed(Tenant::collection_name(), tenant.id, &tenant)
            .await?;

        Ok(tenant)
    }

    async fn import_environments(
        &self,
        ctx: &ImportContext,
        imports: &[EnvironmentImport],
    ) -> AppResult<usize> {
        for import in imports {
            validate_external_id(&import.external_id)?;

            let mut env = Environment::new(ctx.tenant_id, import.name.clone());
            env.external_id = import.external_id.clone();
            env.description = import.description.clone();

            self.storage
                .create_typed(Environment::collection_name(), env.id, &env)
                .await?;
        }

        Ok(imports.len())
    }

    async fn import_roles(&self, ctx: &ImportContext, imports: &[RoleImport]) -> AppResult<usize> {
        for import in imports {
            validate_external_id(&import.external_id)?;

            let mut role = Role::new(ctx.tenant_id, import.name.clone());
            role.external_id = import.external_id.clone();
            role.description = import.description.clone();
            role.permissions = import
                .permissions
                .iter()
                .map(|p| ResourcePermissions {
                    resource: p.resource.clone(),
                    permissions: p.permissions.clone(),
                })
                .collect();

            self.storage
                .create_typed(Role::collection_name(), role.id, &role)
                .await?;
        }

        Ok(imports.len())
    }

    async fn import_groups(
        &self,
        ctx: &ImportContext,
        imports: &[UserGroupImport],
    ) -> AppResult<usize> {
        for import in imports {
            validate_external_id(&import.external_id)?;

            let mut group = UserGroup::new(ctx.tenant_id, import.name.clone());
            group.external_id = import.external_id.clone();
            group.description = import.description.clone();
            group.role_ids = self.resolve_ids(&ctx.roles, &import.roles);

            self.storage
                .create_typed(UserGroup::collection_name(), group.id, &group)
                .await?;
        }

        Ok(imports.len())
    }

    async fn import_users(&self, ctx: &ImportContext, imports: &[UserImport]) -> AppResult<usize> {
        for import in imports {
            validate_external_id(&import.external_id)?;

            let password_hash = hash_password(&import.password)?;
            let mut user =
                User::new(ctx.tenant_id, import.email.clone(), password_hash, import.name.clone());
            user.external_id = import.external_id.clone();
            user.role_ids = self.resolve_ids(&ctx.roles, &import.roles);
            user.group_ids = self.resolve_ids(&ctx.groups, &import.groups);

            self.storage
                .create_typed(User::collection_name(), user.id, &user)
                .await?;
        }

        Ok(imports.len())
    }

    async fn import_tags(&self, ctx: &ImportContext, imports: &[TagImport]) -> AppResult<usize> {
        for import in imports {
            validate_external_id(&import.external_id)?;

            let mut tag = Tag::new(ctx.tenant_id, import.name.clone());
            tag.external_id = import.external_id.clone();

            self.storage
                .create_typed(Tag::collection_name(), tag.id, &tag)
                .await?;
        }

        Ok(imports.len())
    }

    async fn import_categories(
        &self,
        ctx: &ImportContext,
        imports: &[CategoryImport],
    ) -> AppResult<usize> {
        // First pass: create all base categories
        let mut category_ids: HashMap<String, Uuid> = HashMap::new();

        for import in imports {
            validate_external_id(&import.external_id)?;

            let mut category = Category::new(ctx.tenant_id);
            category.external_id = import.external_id.clone();
            category_ids.insert(import.external_id.clone(), category.id);

            self.storage
                .create_typed(Category::collection_name(), category.id, &category)
                .await?;
        }

        // Second pass: create versions with parent references
        for import in imports {
            let category_id = category_ids[&import.external_id];
            let slug = import.slug.clone().unwrap_or_else(|| slugify(&import.name));

            let mut version =
                CategoryVersion::new(ctx.tenant_id, category_id, 1, import.name.clone(), slug);
            version.description = import.description.clone();
            version.parent_id = import.parent.as_ref().and_then(|p| category_ids.get(p).copied());
            version.environment_ids = self.resolve_ids(&ctx.environments, &import.environments);

            self.storage
                .create_typed(CategoryVersion::collection_name(), version.id, &version)
                .await?;
        }

        Ok(imports.len())
    }

    async fn import_entity_types(
        &self,
        ctx: &ImportContext,
        imports: &[EntityTypeImport],
    ) -> AppResult<usize> {
        for import in imports {
            validate_external_id(&import.external_id)?;

            let mut entity_type = EntityType::new(ctx.tenant_id);
            entity_type.external_id = import.external_id.clone();

            self.storage
                .create_typed(EntityType::collection_name(), entity_type.id, &entity_type)
                .await?;

            let slug = import.slug.clone().unwrap_or_else(|| slugify(&import.name));
            let mut version = EntityTypeVersion::new(
                ctx.tenant_id,
                entity_type.id,
                1,
                import.name.clone(),
                slug,
                import.schema.clone(),
            );
            version.description = import.description.clone();
            version.form_schema = import.form_schema.clone();
            version.relations = convert_relation_imports(&import.relations);
            version.environment_ids = self.resolve_ids(&ctx.environments, &import.environments);

            self.storage
                .create_typed(EntityTypeVersion::collection_name(), version.id, &version)
                .await?;
        }

        Ok(imports.len())
    }

    async fn import_entities(
        &self,
        ctx: &ImportContext,
        imports: &[EntityImport],
    ) -> AppResult<usize> {
        for import in imports {
            validate_external_id(&import.external_id)?;

            let entity_type_id = ctx.entity_types.get(&import.entity_type).ok_or_else(|| {
                AppError::Validation(format!("EntityType '{}' not found", import.entity_type))
            })?;

            let mut entity = Entity::new(ctx.tenant_id, *entity_type_id);
            entity.external_id = import.external_id.clone();

            self.storage
                .create_typed(Entity::collection_name(), entity.id, &entity)
                .await?;

            let mut version =
                EntityVersion::new(ctx.tenant_id, entity.id, 1, import.data.clone());

            if let Some(ref status) = import.status {
                version.status = status.clone();
            }

            version.category_ids = self.resolve_ids(&ctx.categories, &import.categories);
            version.tag_ids = self.resolve_ids(&ctx.tags, &import.tags);
            version.environment_ids = self.resolve_ids(&ctx.environments, &import.environments);
            version.author_id = import.author.as_ref().and_then(|a| ctx.users.get(a).copied());

            self.storage
                .create_typed(EntityVersion::collection_name(), version.id, &version)
                .await?;
        }

        Ok(imports.len())
    }

    fn resolve_ids(&self, map: &HashMap<String, Uuid>, external_ids: &[String]) -> Vec<Uuid> {
        external_ids
            .iter()
            .filter_map(|ext_id| map.get(ext_id).copied())
            .collect()
    }

    async fn populate_environment_map(&self, ctx: &mut ImportContext) -> AppResult<()> {
        let envs: Vec<Environment> = self
            .storage
            .list_typed(Environment::collection_name(), &Default::default())
            .await?;

        for env in envs {
            if env.tenant_id == ctx.tenant_id {
                ctx.environments.insert(env.external_id.clone(), env.id);
            }
        }

        Ok(())
    }

    async fn populate_role_map(&self, ctx: &mut ImportContext) -> AppResult<()> {
        let roles: Vec<Role> = self
            .storage
            .list_typed(Role::collection_name(), &Default::default())
            .await?;

        for role in roles {
            if role.tenant_id == ctx.tenant_id {
                ctx.roles.insert(role.external_id.clone(), role.id);
            }
        }

        Ok(())
    }

    async fn populate_group_map(&self, ctx: &mut ImportContext) -> AppResult<()> {
        let groups: Vec<UserGroup> = self
            .storage
            .list_typed(UserGroup::collection_name(), &Default::default())
            .await?;

        for group in groups {
            if group.tenant_id == ctx.tenant_id {
                ctx.groups.insert(group.external_id.clone(), group.id);
            }
        }

        Ok(())
    }

    async fn populate_user_map(&self, ctx: &mut ImportContext) -> AppResult<()> {
        let users: Vec<User> = self
            .storage
            .list_typed(User::collection_name(), &Default::default())
            .await?;

        for user in users {
            if user.tenant_id == ctx.tenant_id {
                ctx.users.insert(user.external_id.clone(), user.id);
            }
        }

        Ok(())
    }

    async fn populate_tag_map(&self, ctx: &mut ImportContext) -> AppResult<()> {
        let tags: Vec<Tag> = self
            .storage
            .list_typed(Tag::collection_name(), &Default::default())
            .await?;

        for tag in tags {
            if tag.tenant_id == ctx.tenant_id {
                ctx.tags.insert(tag.external_id.clone(), tag.id);
            }
        }

        Ok(())
    }

    async fn populate_category_map(&self, ctx: &mut ImportContext) -> AppResult<()> {
        let categories: Vec<Category> = self
            .storage
            .list_typed(Category::collection_name(), &Default::default())
            .await?;

        for category in categories {
            if category.tenant_id == ctx.tenant_id {
                ctx.categories
                    .insert(category.external_id.clone(), category.id);
            }
        }

        Ok(())
    }

    async fn populate_entity_type_map(&self, ctx: &mut ImportContext) -> AppResult<()> {
        let entity_types: Vec<EntityType> = self
            .storage
            .list_typed(EntityType::collection_name(), &Default::default())
            .await?;

        for et in entity_types {
            if et.tenant_id == ctx.tenant_id {
                ctx.entity_types.insert(et.external_id.clone(), et.id);
            }
        }

        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct ImportStats {
    pub tenants: usize,
    pub environments: usize,
    pub roles: usize,
    pub groups: usize,
    pub users: usize,
    pub tags: usize,
    pub categories: usize,
    pub entity_types: usize,
    pub entities: usize,
}

impl ImportStats {
    pub fn merge(&mut self, other: ImportStats) {
        self.tenants += other.tenants;
        self.environments += other.environments;
        self.roles += other.roles;
        self.groups += other.groups;
        self.users += other.users;
        self.tags += other.tags;
        self.categories += other.categories;
        self.entity_types += other.entity_types;
        self.entities += other.entities;
    }

    pub fn total(&self) -> usize {
        self.tenants
            + self.environments
            + self.roles
            + self.groups
            + self.users
            + self.tags
            + self.categories
            + self.entity_types
            + self.entities
    }
}

impl std::fmt::Display for ImportStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Import completed:")?;
        writeln!(f, "  Tenants:      {}", self.tenants)?;
        writeln!(f, "  Environments: {}", self.environments)?;
        writeln!(f, "  Roles:        {}", self.roles)?;
        writeln!(f, "  Groups:       {}", self.groups)?;
        writeln!(f, "  Users:        {}", self.users)?;
        writeln!(f, "  Tags:         {}", self.tags)?;
        writeln!(f, "  Categories:   {}", self.categories)?;
        writeln!(f, "  Entity Types: {}", self.entity_types)?;
        writeln!(f, "  Entities:     {}", self.entities)?;
        writeln!(f, "  Total:        {}", self.total())
    }
}

fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Password hashing failed: {}", e)))
}

fn slugify(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn convert_relation_imports(imports: &[RelationImport]) -> Vec<EntityTypeRelation> {
    imports
        .iter()
        .map(|r| EntityTypeRelation {
            name: r.name.clone(),
            target: r.target.clone(),
            relation_type: r.relation_type.clone(),
            description: r.description.clone(),
            inverse_name: r.inverse_name.clone(),
            cascade_delete: r.cascade_delete,
        })
        .collect()
}
