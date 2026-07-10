use crate::models::client::Client;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write, Seek};
use uuid::Uuid;
use serde_json;

const CLIENT_JSON: &str = "db/clients.json";

pub fn create(name: &str, phone: &str) -> std::io::Result<()> {
    let mut read_file = File::open(CLIENT_JSON).unwrap_or_else(|_| {
        File::create(CLIENT_JSON).unwrap()
    });
    let mut data = String::new();
    read_file.read_to_string(&mut data)?;
    drop(read_file);

    let mut clients: Vec<Client> = serde_json::from_str(&data).unwrap_or_else(|_| Vec::new());

    let new_client = Client {
        id: Uuid::new_v4(),
        name: name.to_string(),
        phone: phone.to_string(),
    };
    clients.push(new_client);

    let json_data = serde_json::to_string(&clients);

    let mut write_file = OpenOptions::new()
        .write(true).
        truncate(true)
        .open(CLIENT_JSON)?;
    write_file.write_all(json_data.as_ref().unwrap().as_bytes())?;
    Ok(())
}

pub fn list() -> std::io::Result<Vec<Client>> {
    let mut file = File::open(CLIENT_JSON)?;

    let mut data = String::new();
    file.read_to_string(&mut data)?;
    drop(file);

    let clients: Vec<Client> = serde_json::from_str(&data).unwrap_or_else(|_| Vec::new());

    Ok(clients)
}

pub fn update(id: Uuid, name: &str, phone: &str) -> std::io::Result<()> {
    let mut clients: Vec<Client> = list()?;

    if let Some(client) = clients.iter_mut().find(|c| c.id == id) {
        client.name = name.to_string();
        client.phone = phone.to_string();
    } else {
        return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "Client not found"));
    }

    let json_data = serde_json::to_string(&clients);
    let mut file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(CLIENT_JSON)?;
    file.set_len(0)?;
    file.seek(std::io::SeekFrom::Start(0))?;
    file.write_all(json_data?.as_bytes())?;

    Ok(())
}

pub fn delete(id: Uuid) -> std::io::Result<()> {
    let mut clients: Vec<Client> = list()?;

    clients.retain(|c| c.id != id);

    let json_data = serde_json::to_string(&clients);
    let mut file = OpenOptions::new().read(true).write(true).open(CLIENT_JSON)?;
    file.set_len(0)?;
    file.seek(std::io::SeekFrom::Start(0))?;
    file.write_all(json_data?.as_bytes())?;

    Ok(())
}