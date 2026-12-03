// src/main.rs
//
// CCR-024: Seaside Resort & Conference Center
// Manages one reservation per run of the program.

mod reservation;

use reservation::Reservation;
use std::io::{self, Write};

// Shows a prompt and returns what the employee typed (without the newline
// or surrounding spaces). Exits cleanly if the input stream has ended.
fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush output");

    let mut input = String::new();
    let bytes_read = io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    if bytes_read == 0 {
        println!();
        println!("No more input available. Exiting.");
        std::process::exit(1);
    }

    input.trim().to_string()
}

// Keeps asking until the employee enters something other than blank.
fn read_required(prompt: &str) -> String {
    loop {
        let input = read_input(prompt);
        if input.is_empty() {
            println!("This field cannot be empty. Please try again.");
        } else {
            return input;
        }
    }
}

// Shows the action menu and keeps asking until the choice is 1, 2, or 3.
fn read_choice() -> String {
    println!("Select Action:");
    println!("1. Check In");
    println!("2. Cancel");
    println!("3. Display Reservation");

    loop {
        let choice = read_input("Choice: ");
        if choice == "1" || choice == "2" || choice == "3" {
            return choice;
        }
        println!("Invalid choice. Please enter 1, 2, or 3.");
    }
}

fn main() {
    // Employee enters the reservation information.
    let reservation_number = read_required("Reservation Number: ");
    let guest_name = read_required("Guest Name: ");
    let room_number = read_required("Room Number: ");

    let mut reservation = Reservation::new(reservation_number, guest_name, room_number);

    // Employee selects an action.
    let choice = read_choice();

    println!();

    match choice.as_str() {
        "1" => {
            let updated = reservation.check_in();
            reservation.display();
            if updated {
                println!("Reservation updated successfully.");
            } else {
                println!(
                    "Cannot check in: reservation is already {}.",
                    reservation.status_label()
                );
            }
        }
        "2" => {
            let updated = reservation.cancel();
            reservation.display();
            if updated {
                println!("Reservation updated successfully.");
            } else {
                println!(
                    "Cannot cancel: reservation is already {}.",
                    reservation.status_label()
                );
            }
        }
        _ => {
            // Choice 3: display only, no status change.
            reservation.display();
        }
    }
}
