struct Link {
    source: String, // the real file or folder, in the repo
    target: String, // where the shortcut goes
}

enum Action {
    Create,
    AlreadyLinked,
    Occupied,
    Skip(String),
}

fn plan(link: &Link) -> Action {
    let target = std::path::Path::new(&link.target);
    let source = std::path::Path::new(&link.source);

    if !source.exists() {
        return Action::Skip(String::from("not found in the repo"));
    }

    if target.is_symlink() {
        match std::fs::read_link(target) {
            Ok(dest) => {
                if dest == source {
                    Action::AlreadyLinked
                } else {
                    Action::Skip(format!("link points elsewhere: {}", dest.display()))
                }
            }
            Err(e) => Action::Skip(format!("could not read link: {}", e)),
        }
    } else if target.exists() {
        Action::Occupied
    } else {
        Action::Create
    }
}

// Returns false if the tool should stop.
fn handle(link: &Link, apply: bool, backup: bool) -> bool {
    match plan(link) {
        Action::Create => {
            if apply {
                match std::os::unix::fs::symlink(&link.source, &link.target) {
                    Ok(()) => {
                        println!("linked:         {}", link.target);
                        true
                    }
                    Err(e) => {
                        println!("FAILED:         {} ({})", link.target, e);
                        false
                    }
                }
            } else {
                println!("would link:     {}", link.target);
                true
            }
        }
        Action::AlreadyLinked => {
            println!("already linked: {}", link.target);
            true
        }
        Action::Occupied => {
            let bak = format!("{}.bak", link.target);
            let bak_path = std::path::Path::new(&bak);

            if !backup {
                println!(
                    "skip:           {} (a real file exists; use --apply --backup)",
                    link.target
                );
                true
            } else if bak_path.exists() || bak_path.is_symlink() {
                println!(
                    "skip:           {} (backup {} already exists)",
                    link.target, bak
                );
                true
            } else if !apply {
                println!("would back up:  {} -> {}, then link", link.target, bak);
                true
            } else {
                if let Err(e) = std::fs::rename(&link.target, &bak) {
                    println!("FAILED:         could not back up {} ({})", link.target, e);
                    return false;
                }
                match std::os::unix::fs::symlink(&link.source, &link.target) {
                    Ok(()) => {
                        println!("backed up+linked: {} (old one is {})", link.target, bak);
                        true
                    }
                    Err(e) => {
                        println!("FAILED:         {} ({})", link.target, e);
                        match std::fs::rename(&bak, &link.target) {
                            Ok(()) => println!("restored:       {}", link.target),
                            Err(e2) => {
                                println!("COULD NOT RESTORE: your original is at {} ({})", bak, e2)
                            }
                        }
                        false
                    }
                }
            }
        }
        Action::Skip(reason) => {
            println!("skip:           {} ({})", link.target, reason);
            true
        }
    }
}

fn main() {
    let home = match std::env::var("HOME") {
        Ok(h) => h,
        Err(e) => {
            println!("could not read HOME: {}", e);
            return;
        }
    };

    let args: Vec<String> = std::env::args().collect();
    let apply = args.contains(&String::from("--apply"));
    let backup = args.contains(&String::from("--backup"));

    let given = match args.iter().skip(1).find(|a| !a.starts_with("--")) {
        Some(p) => p,
        None => {
            println!("usage: linker <dotfiles-repo> [names...] [--apply] [--backup]");
            return;
        }
    };
    let repo_root = match std::fs::canonicalize(given) {
        Ok(path) => path.to_string_lossy().to_string(),
        Err(e) => {
            println!("could not resolve {}: {}", given, e);
            return;
        }
    };
    let repo = format!("{}/.config", repo_root);

    let mut links: Vec<Link> = Vec::new();

    // 1. everything inside the repo's .config goes to ~/.config
    let items = match std::fs::read_dir(&repo) {
        Ok(i) => i,
        Err(e) => {
            println!("could not read repo folder {}: {}", repo, e);
            return;
        }
    };
    for item in items {
        let item = match item {
            Ok(i) => i,
            Err(e) => {
                println!("could not read an entry: {}", e);
                return;
            }
        };
        let name = item.file_name().to_string_lossy().to_string();
        links.push(Link {
            source: format!("{}/{}", repo, name),
            target: format!("{}/.config/{}", home, name),
        });
    }

    // 2. extra files at the repo root go straight into ~
    let extras = [".zshrc"];
    for name in extras.iter() {
        links.push(Link {
            source: format!("{}/{}", repo_root, name),
            target: format!("{}/{}", home, name),
        });
    }

    // 3. sort so the output order is always the same
    links.sort_by(|a, b| a.target.cmp(&b.target));
    let wanted: Vec<&String> = args
        .iter()
        .skip(1)
        .filter(|a| !a.starts_with("--"))
        .skip(1)
        .collect();

    if !wanted.is_empty() {
        links.retain(|l| {
            let name = std::path::Path::new(&l.target)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            wanted.iter().any(|w| **w == name)
        });
        if links.is_empty() {
            println!("no config matches the names you gave");
            return;
        }
    }

    // 4. handle each one, and stop at the first failure
    for link in &links {
        if !handle(link, apply, backup) {
            return;
        }
    }
}
