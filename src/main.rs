
use std::fs::File;
use std::io::{self, Write};

fn main() {
    println!("=== Simple Notes App ===");

    // Ask the user for a note title
    print!("Enter a title for your new note: ");
    io::stdout().flush().unwrap();

    let mut title = String::new();
    io::stdin()
        .read_line(&mut title)
        .expect("Failed to read title");

    let title = title.trim();

    // Create a text file using the title
    let filename = format!("{}.txt", title);

    let mut file = File::create(&filename)
        .expect("Failed to create note");

    // Ask the user for the note content
    print!("Enter your note: ");
    io::stdout().flush().unwrap();

    let mut content = String::new();
    io::stdin()
        .read_line(&mut content)
        .expect("Failed to read note");

    // Write the content into the file
    file.write_all(content.as_bytes())
        .expect("Failed to save note");

    println!("\nNote saved successfully!");
}
