mod editor;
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
    if let Err(e) = File::options().write(true).create_new(true).open(&filename) {
        println!("Could not create note: {}", e);
        return;
    }

    // Open the new, empty note in the editor
    match editor::edit_file(&filename) {
        Ok(_) => println!("Note saved as {}", filename),
        Err(e) => println!("Editor error: {}", e),
    }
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

    match editor::edit_file(filename) {
        Ok(_) => println!("Closed {}", filename),
        Err(e) => println!("Editor error: {}", e),
    }
}