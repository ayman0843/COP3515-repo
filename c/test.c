#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX_EMPLOYEES 100
#define MAX_LINE_LENGTH 256

// Provided structure
typedef struct {
  int id;
  char *lastName;
  char *firstName;
  double hours;
  double rate;
  double grossPay;
} Employee;

// Function Prototypes
void calculateGrossPay(Employee *emp);
int loadEmployees(const char *filename, Employee *employees, int maxCount);
void displayEmployees(Employee *employees, int count);
Employee *searchEmployee(Employee *employees, int count, int targetId);
Employee *findHighestPaid(Employee *employees, int count);
void freeMemory(Employee *employees, int count);

int main() {
  Employee employees[MAX_EMPLOYEES];
  int employeeCount = 0;
  int searchId;
  Employee *foundEmployee = NULL;
  Employee *highestPaid = NULL;

  // 1. Load employees from file
  // Note: Create a file named "employees.txt" in the same directory to test
  // this.
  employeeCount = loadEmployees("employees.txt", employees, MAX_EMPLOYEES);

  if (employeeCount == 0) {
    printf("No employees loaded. Please check the 'employees.txt' file.\n");
    return 1;
  }

  // 2. Display all employees and their gross pay
  printf("--- Employee Payroll ---\n");
  displayEmployees(employees, employeeCount);

  // 3. Identify and display the employee with the highest gross pay
  highestPaid = findHighestPaid(employees, employeeCount);
  if (highestPaid != NULL) {
    printf("\n--- Highest Paid Employee ---\n");
    printf("ID: %d | Name: %s %s | Gross Pay: $%.2f\n", highestPaid->id,
           highestPaid->firstName, highestPaid->lastName,
           highestPaid->grossPay);
  }

  // 4. Provide a way for the user to search for an employee by ID
  printf("\n--- Employee Search ---\n");
  printf("Enter an employee ID to search for: ");
  if (scanf("%d", &searchId) == 1) {
    foundEmployee = searchEmployee(employees, employeeCount, searchId);

    if (foundEmployee != NULL) {
      printf("Record Found - ID: %d | Name: %s %s | Hours: %.2f | Rate: $%.2f "
             "| Gross Pay: $%.2f\n",
             foundEmployee->id, foundEmployee->firstName,
             foundEmployee->lastName, foundEmployee->hours, foundEmployee->rate,
             foundEmployee->grossPay);
    } else {
      printf("Employee with ID %d not found.\n", searchId);
    }
  }

  // 5. Release dynamically allocated memory before terminating
  freeMemory(employees, employeeCount);

  return 0;
}

// Function to calculate gross pay using a pointer parameter
void calculateGrossPay(Employee *emp) {
  if (emp != NULL) {
    emp->grossPay = emp->hours * emp->rate;
  }
}

// Function to read the file, parse strings, and allocate memory
int loadEmployees(const char *filename, Employee *employees, int maxCount) {
  FILE *file = fopen(filename, "r");
  if (file == NULL) {
    printf("Error: Could not open file %s\n", filename);
    return 0;
  }

  char buffer[MAX_LINE_LENGTH];
  int count = 0;

  // Using fgets() to read line by line
  while (count < maxCount && fgets(buffer, sizeof(buffer), file) != NULL) {
    // Using strtok() to parse CSV. Delimiters include newline and carriage
    // return to clean the strings.
    char *token = strtok(buffer, ",\r\n");
    if (token == NULL)
      continue;
    employees[count].id = atoi(token);

    token = strtok(NULL, ",\r\n");
    if (token != NULL) {
      // Dynamically allocate memory using malloc() for last name
      employees[count].lastName =
          (char *)malloc((strlen(token) + 1) * sizeof(char));
      strcpy(employees[count].lastName, token);
    }

    token = strtok(NULL, ",\r\n");
    if (token != NULL) {
      // Dynamically allocate memory using malloc() for first name
      employees[count].firstName =
          (char *)malloc((strlen(token) + 1) * sizeof(char));
      strcpy(employees[count].firstName, token);
    }

    token = strtok(NULL, ",\r\n");
    if (token != NULL) {
      employees[count].hours = atof(token);
    }

    token = strtok(NULL, ",\r\n");
    if (token != NULL) {
      employees[count].rate = atof(token);
    }

    // Calculate gross pay for the current employee
    calculateGrossPay(&employees[count]);

    count++;
  }

  fclose(file);
  return count;
}

// Function to display all processed employees
void displayEmployees(Employee *employees, int count) {
  for (int i = 0; i < count; i++) {
    printf("ID: %-5d | Name: %-10s %-10s | Pay: $%.2f\n", employees[i].id,
           employees[i].firstName, employees[i].lastName,
           employees[i].grossPay);
  }
}

// Function that searches for an employee and returns a pointer to the struct
Employee *searchEmployee(Employee *employees, int count, int targetId) {
  for (int i = 0; i < count; i++) {
    if (employees[i].id == targetId) {
      return &employees[i]; // Return pointer to the found employee
    }
  }
  return NULL; // Return NULL if not found
}

// Function that identifies the employee with the highest gross pay and returns
// a pointer
Employee *findHighestPaid(Employee *employees, int count) {
  if (count == 0)
    return NULL;

  Employee *highest = &employees[0]; // Start by pointing to the first employee

  for (int i = 1; i < count; i++) {
    if (employees[i].grossPay > highest->grossPay) {
      highest = &employees[i]; // Update pointer if a higher pay is found
    }
  }
  return highest;
}

// Function to release dynamically allocated memory using free()
void freeMemory(Employee *employees, int count) {
  for (int i = 0; i < count; i++) {
    if (employees[i].firstName != NULL) {
      free(employees[i].firstName);
      employees[i].firstName = NULL;
    }
    if (employees[i].lastName != NULL) {
      free(employees[i].lastName);
      employees[i].lastName = NULL;
    }
  }
}
