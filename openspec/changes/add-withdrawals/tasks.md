# Tasks

Work each slice test-first: write one failing integration test per scenario in
`crates/osm_domain/tests/`, then the code. Before checking a task off, run
`cargo nextest run --workspace` and
`cargo clippy --workspace --all-targets -- -D warnings`.

## 1. Skipped attempts

- [x] 1.1 Skip an attempt and undo it by declaring again, through the lifting
      order, the proposed load and the declaration checks; verify the tests for
      Declared attempt skipped, No load proposed after a skip, Attempt after a
      skip, Skip undone, Judged attempt skipped and Load of a skipped attempt
      corrected

## 2. Withdrawal

- [x] 2.1 Withdraw an athlete and reverse it, through the lifting order and the
      declaration checks; verify the tests for Injured before the last squat,
      Injured before the squat, Declaration after a withdrawal, Withdrawn athlete
      forced and Withdrawal reversed

## 3. Disqualification

- [x] 3.1 Disqualify an athlete and reverse it, through the lifting order, total
      and rankings; verify the tests for Disqualified for conduct, Disqualification
      without a reason, Disqualification reversed and Disqualified athlete in the
      results, plus a unit test that reversing a withdrawal keeps a disqualification
- [x] 3.2 Ignore the records of a disqualified athlete when raising record
      attempts; verify the tests for Record of a disqualified athlete and Raised
      attempt already judged
- [x] 3.3 Propose no load for an athlete who has withdrawn or is disqualified;
      verify the test for Athlete out of the meet
