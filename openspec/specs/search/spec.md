# Search Specification

## Purpose

Find matching lines across Org files and rank them by relevance.

## Requirements

### Requirement: Line matching

Search SHALL use case-insensitive fuzzy matching and return the source path, snippet and score for each matching line.

#### Scenario: Case difference

- **WHEN** a user searches for `project` in a file containing `PROJECT launch`
- **THEN** the matching line appears with its file path and score

#### Scenario: Blank query

- **WHEN** the query contains only whitespace
- **THEN** search returns no results

### Requirement: Ranking and filtering

Search SHALL rank matches by descending score and apply any requested tag filter before the result limit.

#### Scenario: Limited tagged results

- **WHEN** the highest scoring match has no requested tags and the next match has one of two requested tags with a limit of one
- **THEN** only the second match is returned

#### Scenario: Global ranking

- **WHEN** two files have matches with different scores and the limit is one
- **THEN** the higher scoring match is returned
