What changed in this Client Change Request:

Inventory is now read from a text file: equipment.txt
Each line is one equipment record in CSV: id,name,category,available
Any invalid records will print "ERROR: Invalid equipment record"
If equipment.txt cannot be opened, the program will print an error message and quit the program.

To test my program, I used the cargo run command in the terminal, where the program was able to run with no issues and read off my text file that I placed in the root of my project.