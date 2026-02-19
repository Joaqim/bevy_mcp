use crate::error::BevyMcpError;
use crate::targets::TargetManager;
use rmcp::{
    ErrorData as McpError, ServerHandler,
    handler::server::tool::ToolRouter,
    handler::server::wrapper::Parameters,
    model::*,
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

// --- Parameter structs ---

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WorldQueryParams {
    /// Component type paths to fetch (e.g. ["bevy_transform::components::transform::Transform"])
    pub components: Option<Vec<String>>,
    /// Optional component type paths to fetch (won't fail if missing)
    pub option: Option<Vec<String>>,
    /// Component type paths to check existence of (returns bool)
    pub has: Option<Vec<String>>,
    /// Filter: only include entities that have ALL of these components
    pub with: Option<Vec<String>>,
    /// Filter: exclude entities that have ANY of these components
    pub without: Option<Vec<String>>,
    /// If true, return an error if any required component is missing
    pub strict: Option<bool>,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetComponentsParams {
    /// Entity ID to query
    pub entity: u64,
    /// Component type paths to fetch
    pub components: Vec<String>,
    /// If true, return an error if any component is missing
    pub strict: Option<bool>,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SpawnEntityParams {
    /// Map of component type path -> component value (arbitrary JSON)
    pub components: Value,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct InsertComponentsParams {
    /// Entity ID to modify
    pub entity: u64,
    /// Map of component type path -> component value (arbitrary JSON)
    pub components: Value,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RemoveComponentsParams {
    /// Entity ID to modify
    pub entity: u64,
    /// List of component type paths to remove
    pub components: Vec<String>,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DespawnEntityParams {
    /// Entity ID to despawn
    pub entity: u64,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReparentEntitiesParams {
    /// Entity IDs to reparent
    pub entities: Vec<u64>,
    /// New parent entity ID (omit to unparent)
    pub parent: Option<u64>,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetResourcesParams {
    /// Resource type path to fetch
    pub resource: String,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct InsertResourcesParams {
    /// Resource type path
    pub resource: String,
    /// Resource value (arbitrary JSON)
    pub value: Value,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListComponentsParams {
    /// Entity ID (omit to list all registered components)
    pub entity: Option<u64>,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RegistrySchemaParams {
    /// Only include types from these crates
    pub with_crates: Option<Vec<String>>,
    /// Exclude types from these crates
    pub without_crates: Option<Vec<String>>,
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RpcDiscoverParams {
    /// Target Bevy instance name (omit for default)
    pub target: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ManageTargetsParams {
    /// Action to perform: "add", "remove", "list", or "set_default"
    pub action: String,
    /// Target name (required for add, remove, set_default)
    pub name: Option<String>,
    /// Host address (required for add)
    pub host: Option<String>,
    /// Port number (required for add)
    pub port: Option<u16>,
}

// --- Server ---

#[derive(Clone)]
pub struct BevyMcp {
    targets: TargetManager,
    tool_router: ToolRouter<Self>,
}

impl BevyMcp {
    pub fn new(targets: TargetManager) -> Self {
        Self {
            targets,
            tool_router: Self::tool_router(),
        }
    }

    async fn brp_call(
        &self,
        target: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<CallToolResult, McpError> {
        let client = self
            .targets
            .client_for(target)
            .await
            .map_err(McpError::from)?;
        let result = client.call(method, params).await.map_err(McpError::from)?;
        let text = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::from(BevyMcpError::from(e)))?;
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }
}

#[tool_router]
impl BevyMcp {
    #[tool(description = "Query entities in the Bevy world. Returns matching entities with requested component data. Use 'components' for required data, 'option' for optional data, 'has' for existence checks, 'with'/'without' for filtering.")]
    async fn world_query(
        &self,
        params: Parameters<WorldQueryParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let mut data = json!({});
        if let Some(ref c) = p.components {
            data["components"] = json!(c);
        }
        if let Some(ref o) = p.option {
            data["option"] = json!(o);
        }
        if let Some(ref h) = p.has {
            data["has"] = json!(h);
        }

        let mut filter = json!({});
        if let Some(ref w) = p.with {
            filter["with"] = json!(w);
        }
        if let Some(ref wo) = p.without {
            filter["without"] = json!(wo);
        }

        let mut brp_params = json!({ "data": data });
        if filter != json!({}) {
            brp_params["filter"] = filter;
        }
        if let Some(strict) = p.strict {
            brp_params["strict"] = json!(strict);
        }

        self.brp_call(p.target.as_deref(), "world.query", brp_params)
            .await
    }

    #[tool(description = "Get specific components from an entity by its ID.")]
    async fn world_get_components(
        &self,
        params: Parameters<GetComponentsParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let mut brp_params = json!({
            "entity": p.entity,
            "components": p.components,
        });
        if let Some(strict) = p.strict {
            brp_params["strict"] = json!(strict);
        }
        self.brp_call(p.target.as_deref(), "world.get_components", brp_params)
            .await
    }

    #[tool(description = "Spawn a new entity with the given components. Components is a map of type_path -> value (arbitrary JSON matching Bevy's reflect serialization).")]
    async fn world_spawn_entity(
        &self,
        params: Parameters<SpawnEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let brp_params = json!({ "components": p.components });
        self.brp_call(p.target.as_deref(), "world.spawn_entity", brp_params)
            .await
    }

    #[tool(description = "Insert or update components on an existing entity.")]
    async fn world_insert_components(
        &self,
        params: Parameters<InsertComponentsParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let brp_params = json!({
            "entity": p.entity,
            "components": p.components,
        });
        self.brp_call(p.target.as_deref(), "world.insert_components", brp_params)
            .await
    }

    #[tool(description = "Remove components from an entity.")]
    async fn world_remove_components(
        &self,
        params: Parameters<RemoveComponentsParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let brp_params = json!({
            "entity": p.entity,
            "components": p.components,
        });
        self.brp_call(p.target.as_deref(), "world.remove_components", brp_params)
            .await
    }

    #[tool(description = "Despawn (delete) an entity and all its components.")]
    async fn world_despawn_entity(
        &self,
        params: Parameters<DespawnEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let brp_params = json!({ "entity": p.entity });
        self.brp_call(p.target.as_deref(), "world.despawn_entity", brp_params)
            .await
    }

    #[tool(description = "Reparent entities to a new parent. Omit parent to unparent.")]
    async fn world_reparent_entities(
        &self,
        params: Parameters<ReparentEntitiesParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let mut brp_params = json!({ "entities": p.entities });
        if let Some(parent) = p.parent {
            brp_params["parent"] = json!(parent);
        }
        self.brp_call(p.target.as_deref(), "world.reparent_entities", brp_params)
            .await
    }

    #[tool(description = "Get a resource value by type path.")]
    async fn world_get_resources(
        &self,
        params: Parameters<GetResourcesParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let brp_params = json!({ "resource": p.resource });
        self.brp_call(p.target.as_deref(), "world.get_resources", brp_params)
            .await
    }

    #[tool(description = "Insert or update a resource value.")]
    async fn world_insert_resources(
        &self,
        params: Parameters<InsertResourcesParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let brp_params = json!({
            "resource": p.resource,
            "value": p.value,
        });
        self.brp_call(p.target.as_deref(), "world.insert_resources", brp_params)
            .await
    }

    #[tool(description = "List component type paths. If entity is provided, lists components on that entity. Otherwise lists all registered component types.")]
    async fn world_list_components(
        &self,
        params: Parameters<ListComponentsParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let brp_params = match p.entity {
            Some(entity) => json!({ "entity": entity }),
            None => json!({}),
        };
        self.brp_call(p.target.as_deref(), "world.list_components", brp_params)
            .await
    }

    #[tool(description = "Get the type registry schema from the Bevy app. Use with_crates/without_crates to filter.")]
    async fn registry_schema(
        &self,
        params: Parameters<RegistrySchemaParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        let mut brp_params = json!({});
        if let Some(ref wc) = p.with_crates {
            brp_params["with_crates"] = json!(wc);
        }
        if let Some(ref woc) = p.without_crates {
            brp_params["without_crates"] = json!(woc);
        }
        self.brp_call(p.target.as_deref(), "registry.schema", brp_params)
            .await
    }

    #[tool(description = "Discover available RPC methods on the Bevy app.")]
    async fn rpc_discover(
        &self,
        params: Parameters<RpcDiscoverParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        self.brp_call(p.target.as_deref(), "rpc.discover", json!({}))
            .await
    }

    #[tool(description = "Manage Bevy target connections. Actions: 'list' (show all targets), 'add' (requires name, host, port), 'remove' (requires name), 'set_default' (requires name).")]
    async fn manage_targets(
        &self,
        params: Parameters<ManageTargetsParams>,
    ) -> Result<CallToolResult, McpError> {
        let p = params.0;
        match p.action.as_str() {
            "list" => {
                let targets = self.targets.list().await;
                let default = self.targets.get_default().await;
                let mut entries: Vec<Value> = targets
                    .into_iter()
                    .map(|(name, host, port)| {
                        json!({
                            "name": name,
                            "host": host,
                            "port": port,
                            "is_default": name == default,
                        })
                    })
                    .collect();
                entries.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
                let text = serde_json::to_string_pretty(&entries)
                    .map_err(|e| McpError::from(BevyMcpError::from(e)))?;
                Ok(CallToolResult::success(vec![Content::text(text)]))
            }
            "add" => {
                let name = p
                    .name
                    .ok_or_else(|| McpError::invalid_params("name is required for add", None))?;
                let host = p
                    .host
                    .ok_or_else(|| McpError::invalid_params("host is required for add", None))?;
                let port = p
                    .port
                    .ok_or_else(|| McpError::invalid_params("port is required for add", None))?;
                self.targets.add(name.clone(), host.clone(), port).await;
                Ok(CallToolResult::success(vec![Content::text(format!(
                    "Added target '{name}' at {host}:{port}"
                ))]))
            }
            "remove" => {
                let name = p.name.ok_or_else(|| {
                    McpError::invalid_params("name is required for remove", None)
                })?;
                if self.targets.remove(&name).await {
                    Ok(CallToolResult::success(vec![Content::text(format!(
                        "Removed target '{name}'"
                    ))]))
                } else {
                    Err(McpError::invalid_params(
                        format!("target '{name}' not found"),
                        None,
                    ))
                }
            }
            "set_default" => {
                let name = p.name.ok_or_else(|| {
                    McpError::invalid_params("name is required for set_default", None)
                })?;
                self.targets
                    .set_default(name.clone())
                    .await
                    .map_err(McpError::from)?;
                Ok(CallToolResult::success(vec![Content::text(format!(
                    "Default target set to '{name}'"
                ))]))
            }
            other => Err(McpError::invalid_params(
                format!("unknown action: '{other}'. Use: list, add, remove, set_default"),
                None,
            )),
        }
    }
}

#[tool_handler]
impl ServerHandler for BevyMcp {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "MCP server bridging to Bevy game engine instances via the Bevy Remote Protocol (BRP). \
                 Query and manipulate entities, components, and resources in running Bevy applications."
                    .into(),
            ),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}
