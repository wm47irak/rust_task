# Setup Kiro Agent - After Git Clone

## Overview

Kiro agent trusted commands are stored in your user directory (`~/.kiro/argv.json`), not in the project repository. This is a security feature - trusted commands are personal to each developer.

## What You Get When You Clone

When someone clones your repo, they get:
- ✅ All source code
- ✅ All documentation
- ✅ Backend API
- ✅ Specifications
- ✅ Configuration files

What they DON'T get:
- ❌ Kiro trusted commands (personal security config)
- ❌ Kiro hooks (personal preferences)
- ❌ Kiro MCP servers (personal setup)

## Setup Steps After Cloning

### Step 1: Install Rust (if not installed)
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Step 2: Setup Backend
```bash
cd backend
cp .env.example .env
# Edit .env with your database credentials
cargo run --release
```

### Step 3: Setup Kiro Agent (Optional)

If you want to use Kiro with the same trusted commands as the original project:

1. Open Kiro settings
2. Navigate to "Agent Settings" → "Trusted Commands"
3. Add the commands you need

Or manually edit `~/.kiro/argv.json`:

```json
{
  "trustedCommands": [
    {
      "name": "cargo-check",
      "command": "cargo check",
      "description": "Run cargo check on the project"
    },
    {
      "name": "cargo-build",
      "command": "cargo build --release",
      "description": "Build the project in release mode"
    },
    {
      "name": "cargo-test",
      "command": "cargo test",
      "description": "Run tests"
    }
  ]
}
```

### Step 4: Run Desktop App
```bash
cargo run --release
```

## Alternative: Use Kiro Steering Files

Instead of trusted commands, you can use Kiro steering files which ARE included in git:

1. Create `.kiro/steering/` folder in your project
2. Add steering files with project-specific instructions
3. These will be available to everyone who clones

Example steering file:
```markdown
# Project Setup

When working on this project:

1. Always run `cargo check` before committing
2. Run `cargo test` after making changes
3. Update documentation when adding features
4. Use pure Rust - no JavaScript or Python
```

## Why Trusted Commands Are Not Shared

Trusted commands are personal for security reasons:
- They contain commands that can modify your system
- They're tied to your specific development environment
- Sharing them could be a security risk

## What to Share Instead

Share these via git:
- ✅ Steering files (`.kiro/steering/`)
- ✅ Project documentation
- ✅ Setup scripts
- ✅ Configuration templates (like `.env.example`)
- ✅ MCP server configs (if needed)

## Summary

After cloning:
1. Setup Rust and dependencies
2. Configure backend database
3. (Optional) Set up Kiro trusted commands manually
4. Start developing!
