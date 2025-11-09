// Lua plugin runtime
// TODO: Implement using mlua

use mlua::{Lua, Result};

pub struct PluginRuntime {
    lua: Lua,
}

impl PluginRuntime {
    pub fn new() -> Result<Self> {
        let lua = Lua::new();
        Ok(Self { lua })
    }
    
    pub fn load_plugin(&self, path: &str) -> Result<()> {
        // TODO: Load and execute Lua plugin
        self.lua.load(path).exec()?;
        Ok(())
    }
}
