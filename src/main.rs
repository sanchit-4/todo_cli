use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

// ---- 1. Defining the Data Structures ----

// A single To-Do item.
// `Clone` is needed to pass it around. `Serialize` and `Deserialize` are for JSON.
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Task {
    description: String,
    completed: bool,
}

// ---- 2. Defining the Command-Line Interface ----

// `clap` will generate the parser from this struct.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

// This enum represents all the possible subcommands our app can take.
#[derive(Subcommand, Debug)]
enum Commands {
    /// Add a new task to the list
    Add {
        /// The description of the task
        task: String,
    },
    /// List all tasks
    List,
    /// Mark a task as done
    Done {
        /// The 1-based ID of the task
        id: usize,
    },
    /// Remove a task from the list
    Remove {
        /// The 1-based ID of the task
        id: usize,
    },
}

fn main() -> Result<()> {
    // 1. Parse the command-line arguments using clap.
    let cli = Cli::parse();

    // 2. Get the path to our data file.
    let file_path = get_tasks_file_path()?;

    // 3. Load the existing tasks from the file.
    let mut tasks = load_tasks(&file_path)?;

    // 4. Use a `match` statement to dispatch to the correct function based on the command.
    match cli.command {
        Commands::Add { task } => {
            add_task(&mut tasks, task);
        }
        Commands::List => {
            list_tasks(&tasks);
        }
        Commands::Done { id } => {
            complete_task(&mut tasks, id)?;
        }
        Commands::Remove { id } => {
            remove_task(&mut tasks, id)?;
        }
    }

    // 5. Save the (potentially modified) list of tasks back to the file.
    save_tasks(&file_path, &tasks)?;

    Ok(())
}

// (Add this to the bottom of src/main.rs)

fn add_task(tasks: &mut Vec<Task>, description: String) {
    let new_task = Task {
        description,
        completed: false,
    };
    tasks.push(new_task);
    println!("Added task.");
}

fn list_tasks(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("No tasks yet!");
        return;
    }

    for (index, task) in tasks.iter().enumerate() {
        let status = if task.completed { "[x]" } else { "[ ]" };
        // We add 1 to the index to make it a user-friendly 1-based ID.
        println!("{:>3}. {} {}", index + 1, status, task.description);
    }
}

fn complete_task(tasks: &mut Vec<Task>, id: usize) -> Result<()> {
    // `get_mut` provides a mutable reference to the item.
    if let Some(task) = tasks.get_mut(id - 1) { // -1 to convert from 1-based ID to 0-based index
        task.completed = true;
        println!("Task {} marked as done.", id);
    } else {
        anyhow::bail!("Task with ID {} not found.", id); // `bail!` creates and returns an error.
    }
    Ok(())
}

fn remove_task(tasks: &mut Vec<Task>, id: usize) -> Result<()> {
    if id > 0 && id <= tasks.len() {
        tasks.remove(id - 1); // -1 to convert from 1-based ID to 0-based index
        println!("Task {} removed.", id);
    } else {
        anyhow::bail!("Task with ID {} not found.", id);
    }
    Ok(())
}

// (Add this to the bottom of src/main.rs)

fn get_tasks_file_path() -> Result<PathBuf> {
    // Find the user's home directory.
    let home_dir = dirs::home_dir().context("Could not find home directory")?;
    let app_dir = home_dir.join(".todo_cli");

    // Create the app directory if it doesn't exist.
    fs::create_dir_all(&app_dir)?;

    Ok(app_dir.join("tasks.json"))
}

fn load_tasks(path: &PathBuf) -> Result<Vec<Task>> {
    // If the file doesn't exist, return an empty list of tasks.
    if !path.exists() {
        return Ok(Vec::new());
    }

    // Read the file's contents into a string.
    let content = fs::read_to_string(path)
        .context(format!("Failed to read from file: {:?}", path))?;
    
    // If the file is empty, also return an empty list.
    if content.is_empty() {
        return Ok(Vec::new());
    }

    // Deserialize the JSON string into a Vec<Task>.
    let tasks: Vec<Task> = serde_json::from_str(&content)
        .context("Failed to parse tasks from file. The file may be corrupt.")?;

    Ok(tasks)
}

fn save_tasks(path: &PathBuf, tasks: &[Task]) -> Result<()> {
    // Serialize the tasks into a pretty-printed JSON string.
    let content = serde_json::to_string_pretty(tasks)?;

    // Write the string to the file.
    fs::write(path, content)
        .context(format!("Failed to write to file: {:?}", path))?;

    Ok(())
}