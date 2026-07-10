use std::io;

mod models;
mod screen;
mod services;

use screen::display;
fn main() {
    loop {
        println!("CRUD Clients");
        println!("\
1. Create Clients
2. List Clients
3. Update Clients
4. Delete Clients
5. Quit\n\n
        ");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).expect("Failed to read line");

        match choice.trim() {
            "1" => display::create_client(),
            "2" => {
                if let Err(e) = display::list_clients() {
                    eprintln!("Error listing clients: {}", e);
                }
            },
            "3" => {
                if let Err(e) = display::update_clients() {
                    eprintln!("Error updating clients: {}", e);
                }
            },
            "4" => {
                if let Err(e) = display::delete_client() {
                    eprintln!("Error deleting clients: {}", e);
                }
            },
            "5" => {
                println!("Exiting...");
                break;
            },
            _ => println!("Invalid choice"),
        }
    }
}
