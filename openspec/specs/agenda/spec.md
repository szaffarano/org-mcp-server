# Agenda Specification

## Purpose

Collect dated entries from configured agenda files for a selected period.

## Requirements

### Requirement: Date selection

Agenda views SHALL include entries with a scheduled date, deadline or active timestamp in the inclusive date range.

#### Scenario: Boundary dates

- **WHEN** one entry is scheduled on the first day and another is due on the last day
- **THEN** both entries appear in the unfiltered view

#### Scenario: Overdue task

- **WHEN** an unfinished TODO has a non-repeating deadline yesterday
- **THEN** the unfiltered today view includes the task

### Requirement: Task state filter

Agenda views SHALL apply requested TODO state filters before limiting results.

#### Scenario: Filtered view

- **WHEN** a DONE entry precedes a TODO entry in range and the user requests only TODO with a limit of one
- **THEN** the TODO entry is returned
