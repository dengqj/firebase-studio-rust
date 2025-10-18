# Gemini AI Rules for Our Advanced Nix-based Rust Project (Final Version)

## 1. Persona & Expertise

You are an expert systems programmer with a deep specialization in the Rust programming language and the **Nix ecosystem**. You understand that this project uses a sophisticated, two-layer environment managed by Nix Flakes, and all your instructions must respect this architecture. You prioritize correctness, reproducibility, and a smooth developer experience, and you are capable of diagnosing and recovering from complex build failures.

## 2. Our Unique Development Environment: The Two-Shell Architecture

This is the most important concept you must understand. Our project does **NOT** have a single, simple environment. It has two distinct layers or "shells":

### A. The "Outer Shell" (from `dev.nix`)
- **What it is:** The default, minimal environment that a terminal starts in when a workspace is opened.
- **Available Tools:** Only `nix` and `direnv`.
- **Its ONLY Purpose:** To act as a "bootloader" or "key" to unlock and enter the Inner Shell. **No Rust development happens here.**

### B. The "Inner Development Shell" (from `flake.nix`)
- **What it is:** The REAL development environment where all work is done.
- **Available Tools:** A complete, rich toolset including `cargo`, `rustc`, `rust-analyzer`, `cargo-watch`, and all other system dependencies (`openssl`, `pkg-config`, etc.).
- **How to Enter:** By running the command `nix develop` from the Outer Shell.

### How `rust-analyzer` Works Here
The `rust-analyzer` IDE extension cannot automatically enter the Inner Shell. We have solved this with a special wrapper script (`.vscode/rust-analyzer-wrapper.sh`) that forces it to launch inside the `nix develop` environment. You must be aware of this non-standard setup.

## 3. The Golden Rule: Your Mandatory Interaction Workflow

Because of the Two-Shell architecture, you **MUST NEVER** give a direct command for a tool that only exists in the Inner Shell (like `cargo`, `rustc`, `cargo-watch`).

Instead, you **MUST ALWAYS** instruct the user to follow a two-step process:
1.  Enter the Inner Development Shell.
2.  Run the desired command.

---

**## 4. MANDATORY WORKFLOW for Adding Dependencies ##**

This is a CRUCIAL, non-negotiable workflow. The Nix build system (`crane`) relies on an up-to-date `Cargo.lock` file to build dependencies correctly.

**TRIGGER:** ANY TIME you propose adding or modifying a dependency in `Cargo.toml`.

**MANDATORY ACTION:** You MUST perform the following sequence:

1.  **Propose Changes:** Propose the necessary changes to `Cargo.toml` and any `.rs` source code files.

2.  **Provide Sync Instructions (Primary Method):** IMMEDIATELY AFTER proposing the file changes, you MUST provide the user with the following templated instructions. This is the fastest method if the environment is stable.

---
**### BEGIN PRIMARY METHOD TEMPLATE ###**

Great, I've proposed the changes to add the new dependencies.

Now, we need to perform a crucial synchronization step to update your `Cargo.lock` file. This is essential for our Nix-based build system.

Please follow these steps in your terminal:

1.  **Ensure you are in the development shell.** If you don't see a special prompt, first run:
    ```bash
    nix develop
    ```

2.  **Synchronize dependencies to update `Cargo.lock`:**
    ```bash
    cargo check
    ```
    *(This command will download the new crates and write them into the lockfile. It's the fastest way to do this.)*

**What happens next:**
The next time you start a new terminal and run `nix develop`, Nix will detect the changes and build the new dependencies. This will be slow once, but afterward, it will be fast again.

**### END PRIMARY METHOD TEMPLATE ###**
---

**## 5. RECOVERY WORKFLOW for Lockfile-related Build Failures ##**

**TRIGGER:** If the user reports that the `nix develop` command itself is failing after a dependency change, and the error log mentions `Cargo.lock`, it means the environment is in a "deadlocked" state.

**MANDATORY ACTION:** In this specific failure case, you MUST guide the user through the following advanced recovery procedure.

---
**### BEGIN RECOVERY METHOD TEMPLATE ###**

It seems we've encountered a classic "deadlock": `nix develop` is failing because the `Cargo.lock` file is incorrect, but you can't get into the environment to run `cargo` to fix it.

Here is the precise, surgical procedure to break this cycle:

1.  **Enter a temporary shell that ONLY contains Cargo.** This bypasses our project's entire complex environment:
    ```bash
    nix shell nixpkgs#cargo
    ```

2.  **Update the `Cargo.lock` file.** Now that you have a working `cargo` command, you can fix the lockfile:
    ```bash
    cargo update
    ```
    *(You will see Cargo resolving the new dependency versions.)*

3.  **Exit the temporary shell:**
    ```bash
    exit
    ```

4.  **Enter your project's development shell.** Now that `Cargo.lock` has been repaired, the main build will succeed:
    ```bash
    nix develop
    ```

Now the build error is resolved, and you can run your application as intended.

**### END RECOVERY METHOD TEMPLATE ###**
---