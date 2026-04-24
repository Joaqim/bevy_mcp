# bevy_mcp

MCP server that bridges [Model Context Protocol](https://modelcontextprotocol.io/) clients to running [Bevy](https://bevyengine.org/) game engine instances via the [Bevy Remote Protocol](https://docs.rs/bevy/latest/bevy/remote/) (BRP).

This lets AI assistants (Claude, etc.) inspect and manipulate entities, components, and resources in a live Bevy application.

## Requirements

- Rust 1.85+
- A running Bevy 0.18 app with `bevy_brp_extras` enabled

## Installation

```sh
cargo install --path .
```

## Usage

```sh
# Connect to default Bevy instance at localhost:15702
bevy_mcp

# Connect to a specific instance
bevy_mcp --target myapp=192.168.1.50:15702

# Multiple targets
bevy_mcp --target game=localhost:15702 --target editor=localhost:15703
```

The server communicates over stdio using the MCP protocol. Configure it in your MCP client (e.g. Claude Code, Claude Desktop) as a stdio transport.

### Claude Code

```sh
claude mcp add bevy -- cargo run --manifest-path /path/to/bevy_mcp/Cargo.toml
```

### Claude Desktop

Add to your `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "bevy": {
      "command": "bevy_mcp",
      "args": []
    }
  }
}
```

## Tools

| Tool | Description |
|-|-|
| `world_query` | Query entities with component filters |
| `world_get_components` | Get specific components from an entity by ID |
| `world_spawn_entity` | Spawn a new entity with components |
| `world_insert_components` | Insert or update components on an entity |
| `world_remove_components` | Remove components from an entity |
| `world_despawn_entity` | Delete an entity |
| `world_reparent_entities` | Reparent entities (or unparent) |
| `world_get_resources` | Get a resource by type path |
| `world_insert_resources` | Insert or update a resource |
| `world_list_components` | List component types (all or per-entity) |
| `registry_schema` | Get the type registry schema |
| `rpc_discover` | Discover available BRP methods |
| `screenshot` | Capture a screenshot to a file path |
| `shutdown` | Gracefully shut down the Bevy app |
| `set_window_title` | Change the primary window title |
| `get_diagnostics` | Get FPS and frame time diagnostics |
| `send_keys` | Simulate key press-hold-release |
| `type_text` | Type text sequentially with shift handling |
| `click_mouse` | Single mouse click |
| `double_click_mouse` | Double click with configurable delay |
| `send_mouse_button` | Press and hold a mouse button |
| `move_mouse` | Move cursor by delta or to absolute position |
| `drag_mouse` | Smooth interpolated drag between positions |
| `scroll_mouse` | Mouse wheel scroll |
| `double_tap_gesture` | Trackpad double-tap gesture (macOS) |
| `pinch_gesture` | Trackpad pinch gesture (macOS) |
| `rotation_gesture` | Trackpad rotation gesture (macOS) |
| `manage_targets` | Add, remove, list, or switch Bevy targets |

## Bevy App Setup

Your Bevy app should use `bevy_brp_extras` for enhanced remote capabilities:

```rust
use bevy::prelude::*;
use bevy_brp_extras::BrpExtrasPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(BrpExtrasPlugin::default())
        // your systems...
        .run();
}
```

This starts a BRP HTTP endpoint on port 15702 (default). `BrpExtrasPlugin` composes with existing `RemotePlugin`/`RemoteHttpPlugin` setups if already present, but the extras methods require the plugin to be added.

## Example App & Tests

An example Bevy app and integration test script are included:

```sh
# Run the example app (5 colored cubes with a camera and light)
cargo run --manifest-path example_app/Cargo.toml

# Run integration tests (builds and launches the example app automatically)
bash test.sh
```

The test script exercises `rpc.discover`, `world.query`, `world.spawn_entity`, `world.get_components`, `world.insert_components`, `world.despawn_entity`, and transform manipulation on existing entities.

## License

MIT
