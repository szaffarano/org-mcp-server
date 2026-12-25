# Content Access and Navigation Specification

## Purpose

Read Org documents and locate sections by structure or identifier.

## Requirements

### Requirement: Document access

The reader SHALL return file contents for a valid relative path and expose nested headings as a tree.

#### Scenario: Read a document

- **WHEN** a user reads an existing UTF-8 Org file
- **THEN** the original text is returned

#### Scenario: Nested outline

- **WHEN** a level-two heading follows a level-one heading
- **THEN** the outline places the second heading beneath the first

### Requirement: Heading selection

Heading lookup SHALL accept slash-separated titles and return the matching Org subtree.

#### Scenario: Nested path

- **WHEN** a user requests `Work/Notes` in a document with a unique Notes child under Work
- **THEN** the result includes that heading and its body

#### Scenario: Unknown heading

- **WHEN** the requested heading does not exist
- **THEN** lookup reports an invalid heading path

### Requirement: Identifier lookup

ID lookup SHALL search across discovered files using case-sensitive ID values.

#### Scenario: Cross-file lookup

- **WHEN** a unique heading ID occurs in a second file
- **THEN** lookup returns the identified subtree

#### Scenario: Different case

- **WHEN** the only ID is `Abc` and the user requests `abc`
- **THEN** lookup reports an invalid element ID
