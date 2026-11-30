//! Minimal Ratatui app that saves its counter and reports how to resume it.

use std::{
    env,
    error::Error,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    widgets::{Block, Paragraph},
};

fn main() -> Result<(), Box<dyn Error>> {
    let session_path = session_path()?;
    let mut count = load_count(&session_path)?;
    let reporter = progresume::Reporter::from_env()?;
    save_count(&session_path, count)?;
    report_resume_command(reporter.as_ref(), &session_path)?;

    ratatui::run(|terminal| run_app(terminal, &session_path, &mut count, reporter.as_ref()))?;
    Ok(())
}

fn run_app(
    terminal: &mut DefaultTerminal,
    session_path: &Path,
    count: &mut i64,
    reporter: Option<&progresume::Reporter>,
) -> Result<(), Box<dyn Error>> {
    loop {
        terminal.draw(|frame| render(frame, *count))?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Up => *count += 1,
                KeyCode::Down => *count -= 1,
                KeyCode::Char('q') => {
                    // Clear only for an intentional quit. A terminal crash
                    // should leave the last report available for restoration.
                    if let Some(reporter) = reporter {
                        reporter.clear()?;
                    }
                    fs::remove_file(session_path)?;
                    break;
                }
                _ => continue,
            }

            save_count(session_path, *count)?;
            report_resume_command(reporter, session_path)?;
        }
    }
    Ok(())
}

fn render(frame: &mut Frame, count: i64) {
    let text =
        format!("Count: {count}\n\n↑ / ↓ change the count\nq clears the resume record and quits");
    frame.render_widget(
        Paragraph::new(text).block(Block::bordered().title("OSC 7577 resume demo")),
        frame.area(),
    );
}

fn session_path() -> Result<PathBuf, Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    match (args.next(), args.next(), args.next()) {
        (Some(flag), Some(path), None) if flag == "--resume" => Ok(path.into()),
        (None, None, None) => {
            Ok(env::temp_dir().join(format!("progresume-demo-{}.txt", std::process::id())))
        }
        _ => Err(io::Error::new(
            ErrorKind::InvalidInput,
            "usage: counter [--resume SESSION_FILE]",
        )
        .into()),
    }
}

fn load_count(path: &Path) -> Result<i64, Box<dyn Error>> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(contents.trim().parse()?),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(0),
        Err(error) => Err(error.into()),
    }
}

fn save_count(path: &Path, count: i64) -> io::Result<()> {
    fs::write(path, count.to_string())
}

fn report_resume_command(
    reporter: Option<&progresume::Reporter>,
    session_path: &Path,
) -> Result<(), Box<dyn Error>> {
    let Some(reporter) = reporter else {
        return Ok(());
    };
    let executable = env::current_exe()?;
    let cwd = env::current_dir()?;
    let argv = vec![
        executable.to_string_lossy().into_owned(),
        "--resume".to_owned(),
        session_path
            .to_str()
            .ok_or_else(|| io::Error::new(ErrorKind::InvalidInput, "session path is not UTF-8"))?
            .to_owned(),
    ];
    reporter.report(&argv, Some(&cwd))?;
    Ok(())
}
