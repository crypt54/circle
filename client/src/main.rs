mod customerror;
mod model;

use customerror::CustomError;
use std::io;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpStream, tcp::OwnedReadHalf},
};

#[tokio::main]
async fn main() -> Result<(), CustomError> {
    let streamer = TcpStream::connect("127.0.0.1:5050").await?;
    println!("server connected!");

    let (reader, mut writer) = streamer.into_split();
    tokio::spawn(async move {
        if let Err(e) = read_server(reader).await {
            eprintln!("failed to read server!: {}", e);
        }
    });

    let mut username = String::new();
    let mut userid = String::new();
    let mut roomname = String::new();
    let mut command = String::new();

    println!("enter username:");
    io::stdin().read_line(&mut username)?;
    username = username.trim().to_string();

    println!("enter userid:");
    io::stdin().read_line(&mut userid)?;
    userid = userid.trim().to_string();

    println!("enter roomname:");
    io::stdin().read_line(&mut roomname)?;
    roomname = roomname.trim().to_string();

    println!("enter command:");
    io::stdin().read_line(&mut command)?;
    command = command.trim().to_string();

    let data = model::Message {
        username,
        userid,
        roomname,
        command: if command == "create" {
            model::Commands::Create
        } else {
            model::Commands::Join
        },
    };

    let serialized_data = wincode::serialize(&data)?;
    let data_size = serialized_data.len() as u32;

    let mut message_vec = Vec::new();
    message_vec.extend_from_slice(&data_size.to_be_bytes());
    message_vec.extend_from_slice(&serialized_data);

    writer.write_all(&message_vec).await?;

    println!("{:?}", message_vec);

    loop {}
}

async fn read_server(mut reader: OwnedReadHalf) -> Result<(), CustomError> {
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
                let message: model::ServerMessage = wincode::deserialize(&message_vec)?;
                println!("message: {:?}", message);
            }
        }
    }
}
