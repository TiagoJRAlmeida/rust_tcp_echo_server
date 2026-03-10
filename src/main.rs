// Project: tcp_echo
// TO-DO: At this moment only one client can connect at a time. While a client is connected, what a
// second client writes is saved in a buffer and only when the first client disconnects are the
// messages sent. Look how to handle multiple clients at the same time. Maybe threads? Maybe
// another solution? 


use std::net::{TcpListener, TcpStream};
use std::io::{Write, Read};

fn handle_client(mut stream: TcpStream) {
  loop {
    let mut buffer = [0; 1024];
    let bytes_read = stream.read(&mut buffer).expect("Failed while reading from client.");
  
    if bytes_read == 0 {
      println!("Client disconnected!");
      break;
    }

    let client_msg = String::from_utf8_lossy(&buffer[..bytes_read]);
    print!("Client says: {}", client_msg);
    
    // This was my first approach to write back the echo. It works, but there is another way with
    // the macro "format!"
    // let mut server_msg = String::from("Server echo: ");
    // server_msg.push_str(&client_msg);
    // stream.write(server_msg.as_bytes()).expect("Couldn't write back to the client.");
  
    let server_msg = format!("Server echo: {client_msg}");
    stream.write(&server_msg.as_bytes()).expect("Couldn't write back to the client.");
  }
}

fn main() {
  let listener = TcpListener::bind("127.0.0.1:8080").expect("Couldn't bind the listener.");

  for stream in listener.incoming() {
    match stream {
      Ok(stream) => {
        handle_client(stream);
      }
      Err(e) => {
        eprintln!("Failed while listening for connections: {e}");
        break;
      }
    }

  }
  println!("Exit!");
}
