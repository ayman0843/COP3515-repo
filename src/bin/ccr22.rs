use std::io::{self, Write};

const DISTRICT_NAME: &str = "Hillsborough County School District";
const REPORT_TITLE: &str = "Student Grade Report";
const VERSION: &str = "Version 1.0";
const DIVIDER: &str = "----------------------------------------";

// The one and only copy of the student's information.
struct Student {
    id: String,
    name: String,
    grade: u32,
}

// Prompts the teacher and returns a non-empty line of text.
fn read_text(prompt: &str) -> String {
    loop {
        print!("{}", prompt);
        io::stdout().flush().expect("Failed to flush output");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let trimmed = input.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
        println!("Input cannot be empty. Please try again.");
    }
}

// Prompts the teacher and returns a whole-number grade from 0 to 100.
fn read_grade(prompt: &str) -> u32 {
    loop {
        let text = read_text(prompt);
        match text.parse::<u32>() {
            Ok(grade) if grade <= 100 => return grade,
            _ => println!("Please enter a whole number from 0 to 100."),
        }
    }
}

// Changes the grade on the original record (mutable reference, no copy).
fn update_grade(student: &mut Student, new_grade: u32) {
    student.grade = new_grade;
}

// Displays the report by borrowing the original record (read-only reference).
fn display_report(student: &Student) {
    println!();
    println!("{}", DIVIDER);
    println!("{}", DISTRICT_NAME);
    println!("{}", REPORT_TITLE);
    println!("{}", VERSION);
    println!("{}", DIVIDER);
    println!("Student ID : {}", student.id);
    println!("Student Name : {}", student.name);
    println!("Current Grade : {}", student.grade);
}

fn main() {
    // Teacher enters the student's information once.
    let name = read_text("Student Name: ");
    let id = read_text("Student ID: ");
    let grade = read_grade("Current Grade: ");

    // Ownership of the strings moves into the one student record.
    let mut student = Student { id, name, grade };

    // Teacher enters the corrected grade.
    let new_grade = read_grade("Updated Grade: ");
    update_grade(&mut student, new_grade);

    // Report reads directly from the same record, so it shows the new grade.
    display_report(&student);
    println!("Grade updated successfully.");
}
