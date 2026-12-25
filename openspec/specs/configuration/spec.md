# Configuration Specification

## Purpose

Resolve Org settings consistently across the CLI and MCP server.

## Requirements

### Requirement: Source precedence

Configuration SHALL apply defaults, file settings, environment variables and an explicit directory override in increasing priority.

#### Scenario: Environment overrides file

- **WHEN** a file sets the notes filename and `ORG_ORG__ORG_DEFAULT_NOTES_FILE` is set
- **THEN** the environment value determines the notes filename

#### Scenario: Directory override

- **WHEN** an explicit directory and `ORG_ORG__ORG_DIRECTORY` specify different existing directories
- **THEN** the explicit directory is used

### Requirement: Directory validation

The configured Org directory SHALL resolve to an existing directory.

#### Scenario: Regular file

- **WHEN** the selected path points to a regular file
- **THEN** configuration loading fails

#### Scenario: Missing directory

- **WHEN** the selected directory does not exist
- **THEN** configuration loading fails
