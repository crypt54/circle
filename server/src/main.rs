mod customerror;
mod model;

use customerror::CustomError;

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{
        TcpListener, TcpStream,
        // tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
};

#[tokio::main]
async fn main() -> Result<(), CustomError> {
    let listener = TcpListener::bind("127.0.0.1:5050").await?;
    println!("tcp-server started @5050");

    loop {
        let (stream, addr) = listener.accept().await?;
        println!("new client connected @ {:?}", addr);

        tokio::spawn(async move {
            if let Err(e) = handle_stream(stream).await {
                eprintln!("error: {}", e);
            }
        });
    }
}

async fn handle_stream(stream: TcpStream) -> Result<(), CustomError> {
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

                let mut sender_message = Vec::new();
                sender_message.extend_from_slice(&payload);
                sender_message.extend_from_slice(&message_vec);

                writer.write_all(&sender_message).await?;
                println!("{:?}", sender_message);
            }
        }
    }
}
