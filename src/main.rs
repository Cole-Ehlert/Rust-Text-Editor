
use std::fs::{self, File};
use std::io::{self, Write};

fn main() {
    loop {
        println!("\n=== Simple Notes App ===");
        println!("1. Create a new note");
        println!("2. View and edit existing notes");
        println!("3. List all notes");
        println!("4. Exit");

        print!("\nChoose an option: ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => create_note(),
            "2" => edit_note(),
            "3" => {
            list_notes();
            }
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option. Please try again."),
        }
    }
}

// Create a new note
fn create_note() {
    print!("\nEnter a title for your new note: ");
    io::stdout().flush().unwrap();

    let mut title = String::new();
    io::stdin().read_line(&mut title).unwrap();

    let title = title.trim();

    if title.is_empty()
        || !title.chars().all(|c| c.is_ascii_alphanumeric()
            || c == ' ' || c == '-' || c == '_')
    {
        println!("Invalid title. Use letters, numbers, spaces, - or _.");
        return;
    }

    let filename = format!("{}.txt", title);

    // create_new prevents accidentally overwriting an existing note
    let mut file = match File::options()
        .write(true)
        .create_new(true)
        .open(&filename)
    {
        Ok(file) => file,
        Err(e) => {
            println!("Could not create note: {}", e);
            return;
        }
    };

    print!("Enter your note: ");
    io::stdout().flush().unwrap();

    let mut content = String::new();
    io::stdin().read_line(&mut content).unwrap();

    if let Err(e) = file.write_all(content.as_bytes()) {
        println!("Failed to save note: {}", e);
        return;
    }

    println!("Note created successfully!");
}

// List all existing notes
fn list_notes() -> Vec<String> {
    let mut notes = Vec::new();

    println!("\n=== Your Notes ===");

    match fs::read_dir(".") {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();

                if path.is_file()
                    && path.extension().is_some_and(|ext| ext == "txt")
                {
                    if let Some(name) = path.file_name() {
                        notes.push(name.to_string_lossy().into_owned());
                    }
                }
            }
        }
        Err(e) => {
            println!("Could not read directory: {}", e);
            return notes;
        }
    }

    notes.sort();

    if notes.is_empty() {
        println!("No notes found.");
    } else {
        for (index, note) in notes.iter().enumerate() {
            println!("{}. {}", index + 1, note);
        }
    }

    notes
}

// View and edit an existing note
fn edit_note() {
    let notes = list_notes();

    if notes.is_empty() {
        return;
    }

    print!("\nEnter the number of the note you want to edit: ");
    io::stdout().flush().unwrap();

    let mut selection = String::new();
    io::stdin().read_line(&mut selection).unwrap();

    let index: usize = match selection.trim().parse::<usize>() {
        Ok(n) if n > 0 && n <= notes.len() => n - 1,
        _ => {
            println!("Invalid selection.");
            return;
        }
    };

    let filename = &notes[index];

    // Read and display the existing note
    let content = match fs::read_to_string(filename) {
        Ok(content) => content,
        Err(e) => {
            println!("Could not open note: {}", e);
            return;
        }
    };

    println!("\n=== {} ===", filename);
    println!("{}", content);

    // Ask whether the user wants to edit
    print!("\nWould you like to replace this note? (y/n): ");
    io::stdout().flush().unwrap();

    let mut answer = String::new();
    io::stdin().read_line(&mut answer).unwrap();

    if answer.trim().eq_ignore_ascii_case("y") {
        print!("\nEnter the new note content: ");
        io::stdout().flush().unwrap();

        let mut new_content = String::new();
        io::stdin().read_line(&mut new_content).unwrap();

        match fs::write(filename, new_content) {
            Ok(_) => println!("Note updated successfully!"),
            Err(e) => println!("Failed to update note: {}", e),
        }
    } else {
        println!("No changes made.");
    }
}
