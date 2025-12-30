# Contributing to Archwire

Thank you for your interest in contributing to Archwire! This document provides guidelines and information for contributors.

## Code of Conduct

This project follows a code of conduct to ensure a welcoming environment for all contributors. By participating, you agree to:

- Be respectful and inclusive
- Focus on constructive feedback
- Accept responsibility for mistakes
- Show empathy towards other contributors
- Help create a positive community

## How to Contribute

### Reporting Issues

- Use the GitHub issue tracker to report bugs
- Provide detailed steps to reproduce the issue
- Include your system information (Arch Linux version, Rust version, etc.)
- Describe the expected vs. actual behavior
- Attach relevant logs or screenshots if applicable

### Suggesting Features

- Open a GitHub issue with the "enhancement" label
- Clearly describe the proposed feature and its benefits
- Consider how it fits with the project's goals and architecture
- Be open to discussion and feedback

### Contributing Code

1. **Fork the repository** on GitHub
2. **Create a feature branch** from `main`:
   ```bash
   git checkout -b feature/your-feature-name
   ```
3. **Make your changes** following the coding standards below
4. **Test your changes** thoroughly
5. **Commit your changes** with clear, descriptive messages
6. **Push to your fork** and **create a pull request**

## Development Setup

### Prerequisites

- **Rust**: Install the latest stable version from [rustup.rs](https://rustup.rs/)
- **Arch Linux**: This project is designed for Arch-based systems
- **Git**: For version control

### Building and Testing

```bash
# Clone the repository
git clone https://github.com/yourusername/archwire.git
cd archwire

# Build the project
cargo build

# Run tests
cargo test

# Run the application
cargo run

# Run with delta mode
cargo run -- --delta
```

### Development Workflow

1. **Build frequently** to catch compilation errors early
2. **Run tests** before committing changes
3. **Test the TUI** manually to ensure UI functionality works
4. **Check delta functionality** with `cargo run -- --delta`

## Coding Standards

### Rust Code Style

- Follow the official [Rust Style Guide](https://doc.rust-lang.org/1.0.0/style/README.html)
- Use `rustfmt` to format your code:
  ```bash
  cargo fmt
  ```
- Use `clippy` for linting:
  ```bash
  cargo clippy
  ```

### Code Organization

- Keep modules focused and single-purpose
- Use meaningful names for functions, variables, and types
- Add documentation comments (`///`) for public APIs
- Include unit tests for new functionality

### Commit Messages

Follow conventional commit format:

```
type(scope): description

[optional body]

[optional footer]
```

Types:
- `feat`: New features
- `fix`: Bug fixes
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or fixing tests
- `chore`: Maintenance tasks

Examples:
```
feat(packages): add support for package size information
fix(delta): correct parsing of pacman output
docs(readme): update installation instructions
```

## Pull Request Process

1. **Ensure your PR is up-to-date** with the main branch
2. **Write a clear title** and description
3. **Reference related issues** using `#issue-number`
4. **Include screenshots** for UI changes
5. **Ensure CI passes** (if available)
6. **Request review** from maintainers

### PR Review Process

- Maintainers will review your code for:
  - Code quality and style
  - Functionality and correctness
  - Performance implications
  - Security considerations
  - Documentation completeness

- Be open to feedback and be prepared to make changes
- Once approved, a maintainer will merge your PR

## Architecture Guidelines

### MVP Principles

Archwire follows an MVP (Minimum Viable Product) approach:

- Focus on core functionality first
- Keep the codebase simple and maintainable
- Avoid over-engineering
- Prioritize safety and correctness

### Design Philosophy

- **Clarity over cleverness**: Write code that is obvious and straightforward
- **Restraint**: Don't add features just because you can
- **Technical focus**: Keep discussions grounded in implementation details
- **Pragmatic**: Solve real problems, not theoretical ones

### Code Review Guidelines

When reviewing pull requests:

- **Functionality first**: Does it work correctly?
- **Safety**: Does it maintain system safety?
- **Clarity**: Is the code easy to understand?
- **Performance**: Any obvious inefficiencies?
- **Testing**: Adequate test coverage?

### Communication Standards

- Keep discussions technical and focused
- Provide concrete examples when explaining concepts
- Be direct but respectful
- Assume good intent
- Focus on the code, not the person

## Getting Help

- Check existing issues and documentation first
- Use clear, specific questions
- Include relevant context (error messages, system info, etc.)
- Be patient - maintainers have limited time

## Recognition

Contributors who make significant, sustained contributions may be invited to become maintainers. This decision is based on:

- Quality and quantity of contributions
- Understanding of the project's goals
- Ability to work collaboratively
- Commitment to the project's principles

---

*This document reflects the pragmatic, safety-first approach that defines Archwire. We value clear communication and solid engineering over buzzwords and hype.*
