// src/reservation.rs
//
// Reservation data and behavior for Seaside Resort & Conference Center.
// Keeping this in its own module makes it easy to add features later
// (guest check-out, room changes) without rewriting main.rs.

const RESORT_NAME: &str = "Seaside Resort & Conference Center";
const VERSION: &str = "1.0";
const DIVIDER: &str = "----------------------------------------";

// A reservation always has exactly one of these statuses.
pub enum ReservationStatus {
    Reserved,
    CheckedIn,
    // Check-out processing is out of scope for CCR-024, but the status
    // exists so the customer's future "guest checkout" feature can use it.
    #[allow(dead_code)]
    CheckedOut,
    Cancelled,
}

impl ReservationStatus {
    // Text shown to the employee for each status.
    pub fn label(&self) -> &str {
        match self {
            ReservationStatus::Reserved => "Reserved",
            ReservationStatus::CheckedIn => "Checked In",
            ReservationStatus::CheckedOut => "Checked Out",
            ReservationStatus::Cancelled => "Cancelled",
        }
    }
}

pub struct Reservation {
    reservation_number: String,
    guest_name: String,
    room_number: String,
    status: ReservationStatus,
}

impl Reservation {
    // Every new reservation starts out as Reserved.
    pub fn new(reservation_number: String, guest_name: String, room_number: String) -> Reservation {
        Reservation {
            reservation_number,
            guest_name,
            room_number,
            status: ReservationStatus::Reserved,
        }
    }

    // Checks the guest in. Only a Reserved reservation can be checked in.
    // Returns true if the status changed, false if the action was not allowed.
    pub fn check_in(&mut self) -> bool {
        match self.status {
            ReservationStatus::Reserved => {
                self.status = ReservationStatus::CheckedIn;
                true
            }
            _ => false,
        }
    }

    // Cancels the reservation. Only a Reserved reservation can be cancelled.
    // Returns true if the status changed, false if the action was not allowed.
    pub fn cancel(&mut self) -> bool {
        match self.status {
            ReservationStatus::Reserved => {
                self.status = ReservationStatus::Cancelled;
                true
            }
            _ => false,
        }
    }

    // Used to build the "cannot do that" message in main.rs.
    pub fn status_label(&self) -> &str {
        self.status.label()
    }

    // Prints the formatted reservation summary.
    pub fn display(&self) {
        println!("{}", DIVIDER);
        println!("{}", RESORT_NAME);
        println!("Reservation Summary");
        println!("Version {}", VERSION);
        println!("{}", DIVIDER);
        println!("Reservation Number : {}", self.reservation_number);
        println!("Guest Name : {}", self.guest_name);
        println!("Room Number : {}", self.room_number);
        println!("Current Status : {}", self.status.label());
    }
}
