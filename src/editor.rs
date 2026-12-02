use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    style::Print,
    terminal::{self, ClearType},
};
use std::{
    fs,
    io::{self, stdout, Write},
};

// Restores the terminal even if we panic or return early
struct RawGuard;

impl RawGuard {
    fn new() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        execute!(stdout(), terminal::EnterAlternateScreen)?;
        Ok(RawGuard)
    }
}

impl Drop for RawGuard {
    fn drop(&mut self) {
        let _ = execute!(stdout(), terminal::LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

struct Editor {
    lines: Vec<Vec<char>>,
    cx: usize,
    cy: usize,
    row_offset: usize,
    path: String,
    status: String,
}

impl Editor {
    fn new(path: &str) -> Self {
        let text = fs::read_to_string(path).unwrap_or_default();
        let mut lines: Vec<Vec<char>> = text.lines().map(|l| l.chars().collect()).collect();
        if lines.is_empty() {
            lines.push(Vec::new());
        }
        Editor {
            lines,
            cx: 0,
            cy: 0,
            row_offset: 0,
            path: path.to_string(),
            status: String::from("Esc = quit | Ctrl+S = save")
        }
    }

    fn insert_char(&mut self, c: char) {
        self.lines[self.cy].insert(self.cx, c);
        self.cx += 1;
    }

    fn insert_newline(&mut self) {
        let rest = self.lines[self.cy].split_off(self.cx);
        self.lines.insert(self.cy + 1, rest);
        self.cy += 1;
        self.cx = 0;
    }

    fn backspace(&mut self) {
        if self.cx > 0 {
            self.lines[self.cy].remove(self.cx - 1);
            self.cx -= 1;
        } else if self.cy > 0 {
            let line = self.lines.remove(self.cy);
            self.cy -= 1;
            self.cx = self.lines[self.cy].len();
            self.lines[self.cy].extend(line);
        }
    }

    fn delete(&mut self) {
        if self.cx < self.lines[self.cy].len() {
            self.lines[self.cy].remove(self.cx);
        } else if self.cy + 1 < self.lines.len() {
            let next = self.lines.remove(self.cy + 1);
            self.lines[self.cy].extend(next);
        }
    }

    fn move_left(&mut self) {
        if self.cx > 0 {
            self.cx -= 1;
        } else if self.cy > 0 {
            self.cy -= 1;
            self.cx = self.lines[self.cy].len();
        }
    }

    fn move_right(&mut self) {
        if self.cx < self.lines[self.cy].len() {
            self.cx += 1;
        } else if self.cy + 1 < self.lines.len() {
            self.cy += 1;
            self.cx = 0;
        }
    }

    fn move_up(&mut self) {
        if self.cy > 0 {
            self.cy -= 1;
            self.cx = self.cx.min(self.lines[self.cy].len());
        }
    }

    fn move_down(&mut self) {
        if self.cy + 1 < self.lines.len() {
            self.cy += 1;
            self.cx = self.cx.min(self.lines[self.cy].len());
        }
    }

    fn save(&mut self) {
        let mut text: String = self
            .lines
            .iter()
            .map(|l| l.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        text.push('\n'); // end the file with a newline
        self.status = match fs::write(&self.path, text) {
            Ok(_) => {
                format!("Saved {}", self.path)
            }
            Err(e) => format!("Save failed: {}", e),
        };
    }

    fn draw(&mut self) -> io::Result<()> {
        let (cols, rows) = terminal::size()?;
        let (cols, rows) = (cols as usize, rows as usize);
        let text_rows = rows.saturating_sub(1);

        if self.cy < self.row_offset {
            self.row_offset = self.cy;
        }
        if self.cy >= self.row_offset + text_rows {
            self.row_offset = self.cy + 1 - text_rows;
        }

        let mut out = stdout();
        queue!(out, cursor::Hide)?;

        for screen_row in 0..text_rows {
            queue!(out, cursor::MoveTo(0, screen_row as u16), terminal::Clear(ClearType::CurrentLine))?;
            if let Some(line) = self.lines.get(self.row_offset + screen_row) {
                let visible: String = line.iter().take(cols).collect();
                queue!(out, Print(visible))?;
            }
        }

        let status = format!("{}  Ln {}, Col {}", self.status, self.cy + 1, self.cx + 1);
        let status: String = status.chars().take(cols).collect();
        queue!(
            out,
            cursor::MoveTo(0, text_rows as u16),
            terminal::Clear(ClearType::CurrentLine),
            Print(status)
        )?;

        queue!(
            out,
            cursor::MoveTo(
                self.cx.min(cols.saturating_sub(1)) as u16,
                (self.cy - self.row_offset) as u16
            ),
            cursor::Show
        )?;
        out.flush()
    }
}

// opens the file in the editor returns when the user quits
pub fn edit_file(path: &str) -> io::Result<()> {
    let mut editor = Editor::new(path);
    let _guard = RawGuard::new()?;

    loop {
        editor.draw()?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

            if key.code == KeyCode::Esc {
                break;
            }

            match key.code {
                KeyCode::Char('s') if ctrl => editor.save(),
                KeyCode::Char(c) if !ctrl => editor.insert_char(c),
                KeyCode::Enter => editor.insert_newline(),
                KeyCode::Backspace => editor.backspace(),
                KeyCode::Delete => editor.delete(),
                KeyCode::Left => editor.move_left(),
                KeyCode::Right => editor.move_right(),
                KeyCode::Up => editor.move_up(),
                KeyCode::Down => editor.move_down(),
                KeyCode::Home => editor.cx = 0,
                KeyCode::End => editor.cx = editor.lines[editor.cy].len(),
                _ => {}
            }
        }
    }

    Ok(())
}