use std::fs;
use std::io;

// ---------- Application information ----------
const TITLE: &str = "University Equipment Rental System";
const VERSION: &str = "3.0";
const INVENTORY_FILE: &str = "equipment.txt";

// Each equipment record is a tuple: (id, name, category, available)
// The whole inventory is a Vec of these tuples:
//     Vec<(u32, String, String, bool)>

// ---------- Display helpers ----------

// Prints the application title banner.
fn display_header() {
    println!("------------------------------------------------");
    println!("{}", TITLE);
    println!("Version {}", VERSION);
    println!("------------------------------------------------");
}

// Converts an availability bool into display text.
fn status_text(available: bool) -> String {
    if available {
        String::from("Available")
    } else {
        String::from("Not Available")
    }
}

// Prints every record in the inventory, one per line.
fn display_inventory(inventory: &Vec<(u32, String, String, bool)>) {
    println!("Equipment Inventory");
    println!();

    for index in 0..inventory.len() {
        println!(
            "{} {} {} {}",
            inventory[index].0,
            inventory[index].1,
            inventory[index].2,
            status_text(inventory[index].3)
        );
    }
}

// Prints the details of the record at the given position.
fn display_equipment_details(inventory: &Vec<(u32, String, String, bool)>, index: usize) {
    println!("Equipment Found");
    println!("ID: {}", inventory[index].0);
    println!("Name: {}", inventory[index].1);
    println!("Category: {}", inventory[index].2);
    println!("Status: {}", status_text(inventory[index].3));
}

// ---------- File input and parsing ----------

// Opens and reads the inventory file.
// Returns None (after printing an error message) if the file cannot be opened.
fn read_inventory_file(file_name: &str) -> Option<String> {
    match fs::read_to_string(file_name) {
        Ok(text) => Some(text),
        Err(_) => {
            println!("ERROR");
            println!("Unable to open {}", file_name);
            println!("Please verify that the file exists.");
            None
        }
    }
}

// Parses one line of the form: id,name,category,available
// Returns Some(tuple) for a valid record, or None for an invalid one.
fn parse_record(line: &str) -> Option<(u32, String, String, bool)> {
    let (id_text, rest) = match line.split_once(',') {
        Some(pair) => pair,
        None => return None,
    };
    let (name_text, rest) = match rest.split_once(',') {
        Some(pair) => pair,
        None => return None,
    };
    let (category_text, available_text) = match rest.split_once(',') {
        Some(pair) => pair,
        None => return None,
    };

    let id: u32 = match id_text.trim().parse::<u32>() {
        Ok(value) => value,
        Err(_) => return None,
    };

    let name: String = String::from(name_text.trim());
    let category: String = String::from(category_text.trim());
    if name.is_empty() || category.is_empty() {
        return None;
    }

    let available: bool = match available_text.trim() {
        "true" => true,
        "false" => false,
        _ => return None,
    };

    assert!(!name.is_empty());
    assert!(!category.is_empty());

    Some((id, name, category, available))
}

// Converts the file text into a Vec of equipment records.
// Invalid lines are reported and skipped; blank lines are ignored.
fn parse_inventory(contents: &str) -> Vec<(u32, String, String, bool)> {
    let mut inventory: Vec<(u32, String, String, bool)> = Vec::new();

    for line in contents.lines() {
        if line.trim().is_empty() {
            continue;
        }

        match parse_record(line) {
            Some(record) => inventory.push(record),
            None => {
                println!("ERROR: Invalid equipment record");
                println!();
            }
        }
    }

    inventory
}

// ---------- Search and rental ----------

// Looks for the equipment with the given ID.
// Returns Some(position in the Vec) if found, or None if not found.
fn find_equipment(inventory: &Vec<(u32, String, String, bool)>, id: u32) -> Option<usize> {
    let mut index: usize = 0;

    while index < inventory.len() {
        if inventory[index].0 == id {
            return Some(index);
        }
        index += 1;
    }

    None
}

// Handles the SEARCH command: finds the equipment and displays it.
fn search_equipment(inventory: &Vec<(u32, String, String, bool)>, id: u32) {
    match find_equipment(inventory, id) {
        Some(index) => display_equipment_details(inventory, index),
        None => println!("Equipment Not Found"),
    }
}

// Handles the RENT command: marks available equipment as rented.
fn rent_equipment(inventory: &mut Vec<(u32, String, String, bool)>, id: u32) {
    match find_equipment(inventory, id) {
        None => println!("Equipment Not Found"),
        Some(index) => {
            if inventory[index].3 {
                inventory[index].3 = false;
                assert!(!inventory[index].3);
                println!("Rental Successful");
                println!("{} has been rented.", inventory[index].1);
            } else {
                println!("Equipment Not Available");
                println!("{} is currently rented.", inventory[index].1);
            }
        }
    }
}

// Converts the text after a command (such as "1002") into an equipment ID.
fn parse_id(text: &str) -> Option<u32> {
    match text.trim().parse::<u32>() {
        Ok(id) => Some(id),
        Err(_) => None,
    }
}

// ---------- Main program ----------

fn main() {
    assert!(!INVENTORY_FILE.is_empty());

    // Load the inventory (same error handling as the previous release).
    let contents: String = match read_inventory_file(INVENTORY_FILE) {
        Some(text) => text,
        None => return,
    };

    display_header();
    let mut inventory: Vec<(u32, String, String, bool)> = parse_inventory(&contents);
    display_inventory(&inventory);

    println!();
    println!("Commands: SEARCH <id>, RENT <id>, LIST, QUIT");
    println!();

    // Read commands until the user types QUIT or input ends.
    loop {
        let mut input: String = String::new();
        let bytes_read: usize = match io::stdin().read_line(&mut input) {
            Ok(count) => count,
            Err(_) => break,
        };
        if bytes_read == 0 {
            break; // end of input
        }

        let input_trimmed: &str = input.trim();
        if input_trimmed.is_empty() {
            continue;
        }

        // Split "SEARCH 1002" into the command and its argument.
        let (command, argument) = match input_trimmed.split_once(' ') {
            Some((first, second)) => (first, second.trim()),
            None => (input_trimmed, ""),
        };

        match command.to_uppercase().as_str() {
            "SEARCH" => match parse_id(argument) {
                Some(id) => search_equipment(&inventory, id),
                None => {
                    println!("ERROR: Please enter a numeric equipment ID (example: SEARCH 1001)")
                }
            },
            "RENT" => match parse_id(argument) {
                Some(id) => rent_equipment(&mut inventory, id),
                None => println!("ERROR: Please enter a numeric equipment ID (example: RENT 1001)"),
            },
            "LIST" => display_inventory(&inventory),
            "QUIT" | "EXIT" => break,
            _ => println!("Unknown command. Use SEARCH <id>, RENT <id>, LIST, or QUIT."),
        }
        println!();
    }
}
