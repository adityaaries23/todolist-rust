pub struct Task{
    pub description: String,
    pub done: bool,
}

/// add new task
pub fn add_task(tasks: &mut Vec<Task>, desc: String) {
    let task = Task {description: desc, done: false};
    tasks.push(task);
    println!("add new task");
}
/// return list all task
pub fn list_task(tasks: &Vec<Task>) {
    if tasks.is_empty() {
        println!("task empty");
        return;
    }

    println!("tasks: ");
    for (i, task) in tasks.iter().enumerate() {
        let status = if task.done {"[x]"} else { "[ ]" };
        println!("{}. {} {}",i+1, status, task.description);
    }
}
/// update task to done
pub fn mark_done(tasks: &mut Vec<Task>, id: usize) {
    if id == 0 || id > tasks.len() {
        println!("error, id {} not valid", id);
        return;
    }
    let index = id-1;
    tasks[index].done = true;
    println!("done update task");
}
/// remove task
pub fn remove_task(tasks: &mut Vec<Task>, id: usize) {
    if id == 0 || id > tasks.len() {
        println!("error id {} not valid", id);
    }

    let index = id-1;
    tasks.remove(index);
    print!("success remove task");
}