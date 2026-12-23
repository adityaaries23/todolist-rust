mod tasks;

use clap::{Parser, Subcommand};
use crate::tasks::{add_task, Task, list_task, mark_done, remove_task};

#[derive(Parser)]
#[command(name = "todo", version = "1.0", about = "Simple Todo list application")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// add new todo with description
    Add {
        description: String,
    },
    /// list todos
    List,
    /// update a todo
    Done{
        id: usize,
    },
    /// delete todo
    Remove{
        id: usize,
    }
}

fn main() {
    let cli = Cli::parse();
    let mut tasks: Vec<Task> = Vec::new();

    match cli.command {
        Commands::Add {description} => {
            add_task(&mut tasks, description);
        }
        Commands::List => {
            list_task(&tasks);
        }
        Commands::Done {id} => {
            mark_done(&mut tasks, id);
        }
        Commands::Remove {id} => {
            remove_task(&mut tasks, id);
        }
    }
}
