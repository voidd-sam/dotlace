<div align="center">

<img src="assets/logo.svg" alt="dotlace" width="300">

> A small command line tool that symlinks the config files in your dotfiles repo into your home folder. It has no dependencies, never deletes anything, and shows you what it will do before it does it.

</div>

```text
</div>

$ dotlace ~/projects/dotfiles
would link:     /home/sam/.config/kitty
would link:     /home/sam/.config/nvim
skip:           /home/sam/.config/hypr (a real file exists; use --apply --backup)
already linked: /home/sam/.zshrc
```

**Contents**
[Why](#why) · [What it does](#what-it-does) · [Install](#install) · [Usage](#usage) · [How it decides](#how-it-decides) · [New machine](#setting-up-a-new-machine) · [Existing configs](#linking-configs-you-already-have) · [Undo](#undoing-it) · [Extra files](#adding-files-from-the-repo-root) · [Limits](#known-limits) · [Testing](#how-it-was-tested) · [Build](#build-and-license)

---

## Why

I kept my configs in a git repo, but the live files sat in `~/.config`. After every change I copied the file into the repo by hand. Sometimes I forgot, and the repo went stale.

The fix is to keep one real copy in the repo and put a symlink where the program expects the file. Then editing the config edits the repo, and `git status` shows the change right away.

Doing that for a dozen folders by hand is slow and easy to get wrong, so I wrote this. Existing tools like GNU Stow do the same job. I wrote my own to learn Rust, and to get exactly the safety rules I wanted.

## What it does

dotlace reads your repo and creates one symlink per item. The repo mirrors your home folder:

```text
dotfiles/
├── .zshrc                ->  ~/.zshrc
└── .config/
    ├── kitty/            ->  ~/.config/kitty
    ├── nvim/             ->  ~/.config/nvim
    └── starship.toml     ->  ~/.config/starship.toml
```

- Everything inside the repo's `.config/` is linked into `~/.config/`. Folders and single files both work.
- `.zshrc` in the repo root is linked to `~/.zshrc`. This list can be extended, see [Adding files from the repo root](#adding-files-from-the-repo-root).
- Anything else in your repo (a README, wallpapers, install scripts) is ignored.
- Configs on your system that are not in the repo are never looked at.

## Install

You need Rust with Cargo.

```bash
git clone https://github.com/voidd-sam/dotlace.git
cd dotlace
cargo install --path . --root ~/.local
```

This puts the binary at `~/.local/bin/dotlace`. Make sure `~/.local/bin` is in your `PATH`.

To build without installing:

```bash
cargo build --release
./target/release/dotlace --help
```

## Usage

```text
dotlace <dotfiles-repo> [names...] [--apply] [--backup]
```

| Part              | Meaning                                                                            |
| ----------------- | ---------------------------------------------------------------------------------- |
| `<dotfiles-repo>` | Path to your repo. Relative paths are fine, they are turned into full paths first. |
| `names...`        | Optional. Only handle these items, for example `kitty nvim .zshrc`.                |
| `--apply`         | Actually make changes. Without it, dotlace only prints.                            |
| `--backup`        | Allow replacing a real file or folder, by renaming it to `<name>.bak` first.       |

Flags can go anywhere on the line.

```bash
dotlace ~/dotfiles                          # print the plan, change nothing
dotlace ~/dotfiles kitty                    # print the plan for kitty only
dotlace ~/dotfiles --apply                  # link everything that has nothing in the way
dotlace ~/dotfiles kitty --apply --backup   # back up the real kitty folder, then link it
```

Output is sorted, so two runs print the same order.

## How it decides

For each item, dotlace looks at what is at the target path and picks one action. This table is the whole logic.

| What is at the target                        | Default or `--apply`              | `--backup` (dry run)     | `--apply --backup`                     |
| -------------------------------------------- | --------------------------------- | ------------------------ | -------------------------------------- |
| Nothing                                      | links it                          | would link               | links it                               |
| A symlink to the right place in the repo     | says "already linked"             | same                     | same                                   |
| A symlink to somewhere else                  | skips, and prints where it points | same                     | same, never touched                    |
| A real file or folder                        | skips                             | would back up, then link | renames it to `<name>.bak`, then links |
| A real file, and `<name>.bak` already exists | skips                             | skips                    | skips                                  |
| The item is missing from the repo            | skips                             | skips                    | skips                                  |

The two safe rules behind the table:

- A real file is only ever replaced when you pass both `--apply` and `--backup`.
- A symlink that points somewhere else is never replaced. If you want it gone, you remove it yourself.

## Setting up a new machine

This is the case it was written for. Nothing is in the way, so one command is enough.

```bash
mkdir -p ~/.config
git clone <your dotfiles repo> ~/projects/dotfiles
dotlace ~/projects/dotfiles            # read the plan
dotlace ~/projects/dotfiles --apply    # create the links
```

`~/.config` has to exist first. dotlace creates links, not parent folders.

## Linking configs you already have

On a machine that already has real configs, do it one item at a time. dotlace does not compare file contents, so you need to check that yourself.

```bash
# 1. Make sure the repo copy is not older than the live one. No output means identical.
diff -r ~/.config/kitty ~/projects/dotfiles/.config/kitty

# 2. Read the plan.
dotlace ~/projects/dotfiles kitty --backup

# 3. Do it.
dotlace ~/projects/dotfiles kitty --apply --backup

# 4. Open the program and check it still looks right.
```

If step 1 prints differences, decide which side is newer. If it is the live one, copy it into the repo and commit before you link. Otherwise the older repo version takes over, and your newer file ends up in `kitty.bak`.

> [!NOTE]
> Start with a config that is cheap to get wrong, like a terminal or a system monitor. Do your window manager last.

Once everything has worked for a few days, delete the `.bak` folders yourself. dotlace never does.

## Undoing it

There is no unlink command yet. By hand, for one item:

```bash
rm ~/.config/kitty                                  # removes the link only
mv ~/.config/kitty.bak ~/.config/kitty              # puts the old folder back
```

If you have no `.bak`, copy the repo version back instead:

```bash
rm ~/.config/kitty
cp -r ~/projects/dotfiles/.config/kitty ~/.config/kitty
```

> [!WARNING]
> Type `rm` on a symlink without a trailing slash and without `-r`. Tab completion often adds the slash, and `rm -r ~/.config/kitty/` can delete the files inside your repo. Look at the command before you press Enter.

## Adding files from the repo root

The `.config` rule covers most things. Files that live directly in your home folder, like `.zshrc`, come from a short list in `src/main.rs`:

```rust
let extras = [".zshrc"];
```

To also link `.gitconfig`, change it to:

```rust
let extras = [".zshrc", ".gitconfig"];
```

Each name is linked from `<repo>/<name>` to `~/<name>`. Rebuild and reinstall afterwards.

## Known limits

I would rather you read these now than find them later.

- **It does not compare contents.** See [Linking configs you already have](#linking-configs-you-already-have).
- **The rollback path has never run.** If the link fails right after the rename, the code tries to rename the backup back and says so. That code is short, but I could not make it fail in a test.
- **Exit status is always 0.** Even when it prints `FAILED`, the process exits normally. Read the output, and do not rely on it in a script.
- **It stops at the first failed step.** Skips do not stop it, but a failed rename or link does. Items handled before the failure stay changed.
- **Parent folders are not created.** If `~/.config` does not exist, the first link fails.
- **Extra root files need a code change.** There is no config file for the `extras` list yet.
- **Linux only, tested on Arch.** It uses Unix symlinks and has not been run anywhere else.
- **No unlink command.** Undoing is manual.

## How it was tested

The changes to disk come from two calls only, `symlink` and `rename`. There is no delete anywhere in the code, and you can check:

```bash
grep -n "remove_" src/main.rs
```

That prints nothing.

I tested it on a throwaway home folder before touching my real one. dotlace reads `HOME` from the environment, so you can point it at a fake folder:

```bash
mkdir -p /tmp/fakehome/.config/hypr
mkdir -p /tmp/fakehome/projects/dotfiles/.config/{kitty,hypr}
HOME=/tmp/fakehome dotlace /tmp/fakehome/projects/dotfiles --apply --backup
ls -la /tmp/fakehome/.config
```

Cases I ran there:

| Case                                    | Result                     |
| --------------------------------------- | -------------------------- |
| Nothing at the target                   | linked                     |
| Real folder in the way, no `--backup`   | skipped                    |
| Real folder in the way, with `--backup` | renamed to `.bak`, linked  |
| Second run right after                  | "already linked" for all   |
| Link pointing somewhere else            | skipped                    |
| Plain file where a folder should be     | skipped                    |
| Repo path does not exist                | clear error, no crash      |
| `HOME` not set                          | clear error, no crash      |
| Name filter that matches nothing        | prints a message and stops |
| Relative repo path                      | resolved, same result      |

I also used it on my own machine: 12 config folders, `starship.toml` and `.zshrc`, linked one group at a time, each checked in the program afterwards.

## Build and license

```bash
cargo build --release
```

The release profile in `Cargo.toml` turns on link time optimization, strips symbols, and aborts on panic, which keeps the binary small. There are no dependencies, only the standard library.

MIT. See `LICENSE`.
