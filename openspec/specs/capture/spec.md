# Capture Specification

## Purpose

Add entries to Org files while preserving existing notes.

## Requirements

### Requirement: Entry placement

Capture SHALL use the default notes file when no file is specified and create missing heading paths.

#### Scenario: Default destination

- **WHEN** a user captures a title without a file or parent
- **THEN** the entry is appended to the configured default notes file

#### Scenario: Missing child

- **WHEN** a user targets `Work/Meetings` and only `Work` exists
- **THEN** capture creates `Meetings` under `Work` and inserts the entry beneath it

### Requirement: Input validation

Capture SHALL reject blank titles, absolute file paths and parent directory traversal before writing.

#### Scenario: Invalid title

- **WHEN** the title contains only whitespace
- **THEN** capture fails and leaves the target unchanged

#### Scenario: Parent traversal

- **WHEN** the requested file is `../notes.org`
- **THEN** capture rejects the request without writing to that path

### Requirement: Concurrent capture

Capture SHALL serialize writes to the same target and replace its contents atomically.

#### Scenario: Simultaneous appends

- **WHEN** two concurrent captures to one file both succeed
- **THEN** the file retains its previous entries and contains each new entry exactly once
