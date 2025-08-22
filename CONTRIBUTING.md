# Contributing to fmus-guidance

Thank you for your interest in contributing to fmus-guidance! This document provides guidelines and information for contributors.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Contributing Guidelines](#contributing-guidelines)
- [Pull Request Process](#pull-request-process)
- [Coding Standards](#coding-standards)
- [Testing](#testing)
- [Documentation](#documentation)

## Code of Conduct

This project adheres to a code of conduct that we expect all contributors to follow. Please be respectful and constructive in all interactions.

## Getting Started

1. Fork the repository on GitHub
2. Clone your fork locally
3. Create a new branch for your feature or bug fix
4. Make your changes
5. Test your changes
6. Submit a pull request

## Development Setup

### Prerequisites

- Rust 1.70 or later
- Cargo (comes with Rust)

### Setup

```bash
# Clone your fork
git clone https://github.com/mexyusef/fmus-guidance.git
cd fmus-guidance

# Build the project
cargo build

# Run tests
cargo test

# Run examples
cargo run --example basic_usage
```

### Optional Dependencies

For full functionality, you may want to enable additional features:

```bash
# Build with all features
cargo build --all-features

# Build with specific features
cargo build --features "simulation,visualization"
```

## Contributing Guidelines

### Types of Contributions

We welcome several types of contributions:

- **Bug fixes**: Fix issues in existing code
- **New features**: Add new guidance systems, algorithms, or capabilities
- **Documentation**: Improve or add documentation
- **Examples**: Add new examples or improve existing ones
- **Tests**: Add or improve test coverage
- **Performance**: Optimize existing code

### Before You Start

- Check existing issues to see if your contribution is already being worked on
- For major changes, please open an issue first to discuss the proposed changes
- Make sure your contribution aligns with the project's goals and architecture

## Pull Request Process

1. **Create a branch**: Use a descriptive name like `feature/new-guidance-system` or `fix/accuracy-calculation`

2. **Make your changes**: Follow the coding standards and write tests

3. **Test thoroughly**: Ensure all tests pass and add new tests for your changes

4. **Update documentation**: Update relevant documentation and examples

5. **Commit with clear messages**: Use clear, descriptive commit messages

6. **Submit pull request**: Include a clear description of what your PR does

### Pull Request Template

When submitting a PR, please include:

- **Description**: What does this PR do?
- **Motivation**: Why is this change needed?
- **Testing**: How was this tested?
- **Breaking changes**: Are there any breaking changes?
- **Related issues**: Link to any related issues

## Coding Standards

### Rust Style

- Follow standard Rust formatting (`cargo fmt`)
- Use `cargo clippy` to catch common issues
- Write idiomatic Rust code
- Use meaningful variable and function names

### Documentation

- Document all public APIs with rustdoc comments
- Include examples in documentation where helpful
- Keep documentation up to date with code changes

### Error Handling

- Use the `GuidanceResult<T>` type for operations that can fail
- Provide meaningful error messages
- Use appropriate error types from the `error` module

### Testing

- Write unit tests for new functionality
- Add integration tests for complex features
- Ensure tests are deterministic and don't depend on external resources
- Use descriptive test names

## Testing

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with all features
cargo test --all-features

# Run specific test
cargo test test_name

# Run tests with output
cargo test -- --nocapture
```

### Test Organization

- Unit tests: Place in the same file as the code being tested
- Integration tests: Place in the `tests/` directory
- Examples: Ensure all examples compile and run correctly

### Test Guidelines

- Test both success and failure cases
- Use property-based testing where appropriate
- Mock external dependencies
- Keep tests focused and independent

## Documentation

### Types of Documentation

1. **API Documentation**: Rustdoc comments for all public APIs
2. **User Guide**: High-level documentation for users
3. **Examples**: Practical examples showing how to use the library
4. **Technical Documentation**: Architecture and design decisions

### Documentation Standards

- Use clear, concise language
- Include code examples where helpful
- Keep documentation up to date with code changes
- Use proper markdown formatting

### Building Documentation

```bash
# Build documentation
cargo doc

# Build and open documentation
cargo doc --open

# Build documentation with all features
cargo doc --all-features
```

## Specific Areas for Contribution

### High Priority

- **Simulation Engine**: Expand the simulation capabilities
- **Guidance Algorithms**: Implement more guidance algorithms
- **Taxonomy Expansion**: Add more detailed guidance system specifications
- **Performance Optimization**: Optimize critical paths
- **Examples**: Add more comprehensive examples

### Medium Priority

- **Visualization**: Improve visualization capabilities
- **Interoperability**: Enhance integration with other fmus-* modules
- **Analytics**: Add more analysis tools
- **Documentation**: Improve user guides and tutorials

### Getting Help

- Open an issue for questions about contributing
- Check existing documentation and examples
- Look at the codebase for patterns and conventions

## License

By contributing to fmus-guidance, you agree that your contributions will be licensed under the MIT License.
