use std::fs;

// ---------- Application information ----------
// Constants: these values never change while the program runs.
const TITLE: &str = "University Equipment Rental System";
const VERSION: &str = "2.0";
const INVENTORY_FILE: &str = "equipment.txt";

// Parses one line of the form: id,name,category,available
// Returns Some(tuple) for a valid record, or None for an invalid one.
// The tuple temporarily groups the four fields: (id, name, category, available)
fn parse_record(line: &str) -> Option<(u32, String, String, bool)> {
    // Split the line into four pieces. Each split_once returns a tuple
    // (text before the comma, text after the comma), or None if there is no comma.
    let (id_text, rest) = match line.split_once(',') {
        Some(pair) => pair,
        None => return None, // fewer than 4 fields
    };
    let (name_text, rest) = match rest.split_once(',') {
        Some(pair) => pair,
        None => return None, // fewer than 4 fields
    };
    let (category_text, available_text) = match rest.split_once(',') {
        Some(pair) => pair,
        None => return None, // fewer than 4 fields
    };

    // Equipment ID must be a whole number.
    let id: u32 = match id_text.trim().parse::<u32>() {
        Ok(value) => value,
        Err(_) => return None,
    };

    // Name and category are copied into owned Strings and must not be empty.
    let name: String = String::from(name_text.trim());
    let category: String = String::from(category_text.trim());
    if name.is_empty() || category.is_empty() {
        return None;
    }

    // Availability must be exactly "true" or "false".
    // Extra fields (e.g. "true,extra") also fall into the _ case and are rejected.
    let available: bool = match available_text.trim() {
        "true" => true,
        "false" => false,
        _ => return None,
    };

    // Development checks: a valid record should never have empty text fields.
    assert!(!name.is_empty());
    assert!(!category.is_empty());

    Some((id, name, category, available))
}

fn main() {
    // Development check: the file name constant must not be empty.
    assert!(!INVENTORY_FILE.is_empty());

    // ---------- Open and read the inventory file ----------
    let contents: String = match fs::read_to_string(INVENTORY_FILE) {
        Ok(text) => text,
        Err(_) => {
            println!("ERROR");
            println!("Unable to open {}", INVENTORY_FILE);
            println!("Please verify that the file exists.");
            return; // nothing to display, so end normally
        }
    };

    // ---------- Report header ----------
    println!("------------------------------------------------");
    println!("{}", TITLE);
    println!("Version {}", VERSION);
    println!("------------------------------------------------");
    println!("Equipment Inventory");
    println!();

    // ---------- Report body ----------
    // Process the file one line (one equipment record) at a time.
    for line in contents.lines() {
        // Ignore blank lines.
        if line.trim().is_empty() {
            continue;
        }

        match parse_record(line) {
            Some((id, name, category, available)) => {
                // Convert the bool to user-friendly text for display.
                let available_text: &str = if available { "Yes" } else { "No" };

                println!("ID: {}", id);
                println!("Name: {}", name);
                println!("Category: {}", category);
                println!("Available: {}", available_text);
                println!();
            }
            None => {
                // Report the problem and keep processing the remaining records.
                println!("ERROR: Invalid equipment record");
                println!();
            }
        }
    }
}
