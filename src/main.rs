use std::fmt::Error;
use std::fs;
use std::fs::File;
use std::io;
use std::net::TcpListener;
use std::path;

pub enum answers{
    OK(i32),
    Not_Found(i32),
    Internal_Server_Error(i32)
}
pub fn sendAnswer(file:File,answer:answers)->Result<(),Err(&str)>{
    match(answer){
        Not_Found(404) => Err("404 Not Found"),
        Internal_Server_Error(500) => Err("Server Error"),
        OK(200)=> Ok(())
    }
}
pub fn parse_request(reader: &mut BufReader<&TcpStream>) -> Result<(String, String), &'static str> {

}
fn main() {
    // Litening for connections
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    for stream in listener.incoming() {
    }
}
