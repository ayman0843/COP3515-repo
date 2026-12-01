What Changed in This Client Change Request

CCR-002 loaded the inventory from `equipment.txt` and displayed it. CCR-003 lets employees search for equipment by ID and rent equipment while the program is running, and reorganizes the code into reusable functions.

The inventory is now stored in a `Vec<(u32, String, String, bool)>` instead of individual variables. Each tuple is `(id, name, category, available)`.

`SEARCH <id>` displays the equipment's ID, name, category, and status, or prints `Equipment Not Found`.

`RENT <id>` marks available equipment as rented and prints `Rental Successful`. If the equipment is already rented, it prints `Equipment Not Available` instead. Rentals last only for the current run; saving changes to the file is out of scope.

After the inventory is displayed, the program reads commands until the user types `QUIT` (or input ends). Commands are not case-sensitive.

The inventory is now shown one item per line (for example, `1001 Laptop Computer Available`) to match the CCR-003 example output.

The version number was updated from 2.0 to 3.0.

All CCR-002 behavior is preserved: the inventory is read from `equipment.txt`, invalid records print `ERROR: Invalid equipment record` and are skipped, and a missing file prints an error and ends the program normally.

## AI Assistance Used
I used Claude to help with this assignment. It helped me:

Update my CCR-002 code to store the inventory in a Vec, add search and rent commands, and organize the program into functions

Draft the list of questions for the customer, along with the assumptions the code makes

I reviewed the code, I understand how it works, and I compiled and tested it myself using Cargo.
