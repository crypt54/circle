use std::{collections::HashMap, sync::Arc};
use tokio::sync::{Mutex, broadcast};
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

#[derive(Debug)]
pub struct Room {
    pub admin: String,
    pub roomname: String,
    pub users: HashMap<String, broadcast::Receiver<String>>,
    pub tx: broadcast::Sender<String>,
}

pub type Server = Arc<Mutex<HashMap<String, Room>>>;
