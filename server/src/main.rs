mod customerror;
mod model;

use customerror::CustomError;

use std::{collections::HashMap, sync::Arc};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{
        TcpListener, TcpStream,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::{Mutex, broadcast},
};

#[tokio::main]
async fn main() -> Result<(), CustomError> {
    let listener = TcpListener::bind("127.0.0.1:5050").await?;
    println!("tcp-server started @5050");
    let server: model::Server = Arc::new(Mutex::new(HashMap::new()));

    loop {
        let server_clone = server.clone();
        let (stream, addr) = listener.accept().await?;
        println!("new client connected @ {:?}", addr);

        tokio::spawn(async move {
            if let Err(e) = handle_stream(stream, server_clone).await {
                eprintln!("error: {}", e);
            }
        });
    }
}

async fn handle_stream(stream: TcpStream, server: model::Server) -> Result<(), CustomError> {
    let (mut reader, mut writer) = stream.into_split();

    loop {
        let mut payload = [0u8; 4];

        match reader.read_exact(&mut payload).await {
            Err(e) => {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    return Err(CustomError::ClientDisconnected(e));
                }
            }

            Ok(_) => {
                let payload_size = u32::from_be_bytes(payload) as usize;
                let mut message_vec = vec![0u8; payload_size];

                reader.read_exact(&mut message_vec).await?;
                let message: model::Message = wincode::deserialize(&message_vec)?;
                println!("message: {:?}", message);

                match message.command {
                    model::Commands::Create => {
                        create(server.clone(), message, &mut writer).await?;
                    }

                    model::Commands::Join => {
                        join(server.clone(), message, &mut writer).await?;
                    }
                }
            }
        }
    }
}

async fn create(
    server: model::Server,
    message: model::Message,
    writer: &mut OwnedWriteHalf,
) -> Result<(), CustomError> {
    let mut s = server.lock().await;

    if s.contains_key(&message.roomname) {
        println!("room already created!");
    } else {
        let (tx, _) = broadcast::channel::<String>(100);
        let mut users = HashMap::new();
        users.insert(message.userid, tx.subscribe());
        let room = model::Room {
            admin: message.username,
            roomname: message.roomname.clone(),
            users,
            tx,
        };
        s.insert(message.roomname, room);
        println!("{:?}", *s);

        let server_message = model::ServerMessage {
            server: "Server".to_string(),
            message: "room created!".to_string(),
        };
        let serialized_message = wincode::serialize(&server_message)?;
        let s_size = serialized_message.len() as u32;
        let mut m_vec = Vec::new();
        m_vec.extend_from_slice(&s_size.to_be_bytes());
        m_vec.extend_from_slice(&serialized_message);
        writer.write_all(&m_vec).await?;
        println!("op: {:?}", m_vec);
    }
    Ok(())
}

async fn join(server: model::Server, message: model::Message, writer: &mut OwnedWriteHalf) -> Result<(), CustomError> {
    let mut s = server.lock().await;
    if let Some(room) = s.get_mut(&message.roomname) {
        if room.users.contains_key(&message.userid) {
            println!("user already added!");
        } else {
            let user_recv = room.tx.subscribe();
            room.users.insert(message.userid, user_recv);
            println!("user joined");
            println!("join: {:?}", *s);

            let server_message = model::ServerMessage {
                server: "Server".to_string(),
                message: "user added!".to_string(),
            };

            let serialized_message = wincode::serialize(&server_message)?;
            let s_size = serialized_message.len() as u32;
            let mut m_vec = Vec::new();
            m_vec.extend_from_slice(&s_size.to_be_bytes());
            m_vec.extend_from_slice(&serialized_message);
            writer.write_all(&m_vec).await?;
        }
    } else {
        println!("no room created!");
    }
    Ok(())
}
