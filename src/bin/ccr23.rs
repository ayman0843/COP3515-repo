use std::io::{self, Write};

const LINE: &str = "----------------------------------------";
const VERSION: &str = "1.0";

// Each kind of information is kept in its own record.
#[derive(Debug)]
struct Customer {
    id: String,
    name: String,
    license: String,
}

#[derive(Debug)]
struct Vehicle {
    vin: String,
    make: String,
    model: String,
    daily_rate: f64,
}

#[derive(Debug)]
struct Rental {
    agreement_number: String,
    days: u32,
}

// Nested structure: one rental transaction made of the three records above.
#[derive(Debug)]
struct RentalRecord {
    customer: Customer,
    vehicle: Vehicle,
    rental: Rental,
}

// Shows a prompt and returns the trimmed line the employee typed.
fn prompt(label: &str) -> String {
    print!("{}", label);
    io::stdout().flush().expect("Failed to flush output");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn read_customer() -> Customer {
    let id = prompt("Customer ID: ");
    let name = prompt("Customer Name: ");
    let license = prompt("Driver's License: ");

    Customer { id, name, license }
}

fn read_vehicle() -> Vehicle {
    let vin = prompt("VIN: ");
    let make = prompt("Make: ");
    let model = prompt("Model: ");
    let daily_rate: f64 = prompt("Daily Rate: ")
        .parse()
        .expect("Daily rate must be a number");

    Vehicle {
        vin,
        make,
        model,
        daily_rate,
    }
}

fn read_rental() -> Rental {
    let agreement_number = prompt("Rental Agreement: ");
    let days: u32 = prompt("Rental Days: ")
        .parse()
        .expect("Rental days must be a whole number");

    Rental {
        agreement_number,
        days,
    }
}

// Borrows the vehicle and rental; nothing is copied or moved.
fn calculate_cost(vehicle: &Vehicle, rental: &Rental) -> f64 {
    vehicle.daily_rate * rental.days as f64
}

fn display_customer(customer: &Customer) {
    println!("Customer Information");
    println!("{:<16} : {}", "Customer ID", customer.id);
    println!("{:<16} : {}", "Customer Name", customer.name);
    println!("{:<16} : {}", "Driver License", customer.license);
}

fn display_vehicle(vehicle: &Vehicle) {
    println!("Vehicle Information");
    println!("{:<16} : {}", "VIN", vehicle.vin);
    println!("{:<16} : {}", "Make", vehicle.make);
    println!("{:<16} : {}", "Model", vehicle.model);
    println!("{:<16} : ${:.2}", "Daily Rate", vehicle.daily_rate);
}

fn display_rental(rental: &Rental, cost: f64) {
    println!("Rental Information");
    println!("{:<16} : {}", "Agreement Number", rental.agreement_number);
    println!("{:<16} : {}", "Rental Days", rental.days);
    println!("{:<16} : ${:.2}", "Estimated Cost", cost);
}

fn display_summary(record: &RentalRecord) {
    let cost = calculate_cost(&record.vehicle, &record.rental);

    println!();
    println!("{}", LINE);
    println!("Premier Vehicle Rentals");
    println!("Rental Summary");
    println!("Version {}", VERSION);
    println!("{}", LINE);
    display_customer(&record.customer);
    println!("{}", LINE);
    display_vehicle(&record.vehicle);
    println!("{}", LINE);
    display_rental(&record.rental, cost);
    println!("{}", LINE);
    println!("Rental processed successfully.");
}

fn main() {
    println!("Premier Vehicle Rentals - Enter Rental Information");
    println!();

    let customer = read_customer();
    let vehicle = read_vehicle();
    let rental = read_rental();

    let record = RentalRecord {
        customer,
        vehicle,
        rental,
    };

    display_summary(&record);
}
