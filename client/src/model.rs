use wincode::{SchemaRead, SchemaWrite};

#[derive(Debug, SchemaRead, SchemaWrite)]
pub enum Commands {
    Create,
    Join,
}

#[derive(Debug, SchemaRead, SchemaWrite)]
pub struct Message {
    pub username: String,
    pub userid: String,
    pub roomname: String,
    pub command: Commands,
}

#[derive(Debug, SchemaRead, SchemaWrite)]
pub struct ServerMessage {
    pub server: String,
    pub message: String,
}
