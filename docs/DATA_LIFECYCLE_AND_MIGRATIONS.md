# Faculty Q data lifecycle and migration policy

## 1. Scope

This document is the rulebook for schema changes and record deletion in both
backends:

- Python FastAPI: `backend/`
- Rust/Axum: `backend-rust/`

Both backends must stay behaviourally compatible. A change in one must be
mirrored in the other.

## 2. Soft delete (preferred)

Application endpoints must use a soft-delete flag instead of `DELETE` for
user-facing records. All list/detail queries must filter these flags out unless
the endpoint explicitly asks for archived/history data.

| Record | Flag | Behaviour |
| --- | --- | --- |
| User | `users.is_active` | Deactivate rather than delete. Auth rejects inactive users. |
| Assignment | `assignments.is_cancelled` | `DELETE /api/assignments/{id}` sets this to `1`. |
| Project | `projects.is_cancelled` | Cancelled projects are excluded from lists. |
| Timetable | `timetables.is_active` | `deactivate` sets this to `0`; history keeps the row. |

Rationale: colleges need audit history and accidental-deletion recovery. A
cancelled/deactivated row must never be returned by normal student/faculty
queries.

## 3. Hard delete (restricted)

Hard deletes are reserved for explicit administrative cleanup and must cascade
to dependent rows. The following cascades are enforced by SQLite triggers in
both backends (`003_integrity_checks.sql` / `004_cascade_soft_delete.sql` and
`ensure_constraints()`):

| Parent deleted | Dependent rows removed |
| --- | --- |
| `assignments` | `assignment_submissions` |
| `timetables` | `substitutions`, then `timetable_entries` |
| `timetable_entries` | `substitutions` |
| `notifications` | `notification_logs` |

`email_delivery_logs` is append-only audit data and is intentionally **not**
cascaded. Retention/purge of audit logs must be a separate, explicit job.

There are no public hard-delete endpoints for users, faculty profiles, or
student profiles. Deactivate the user instead. If a database administrator
hard-deletes a user, they must first reassign or archive that user's timetables
and assignments.

## 4. Integrity rules

Fresh databases get ORM/table `CHECK` constraints. Existing SQLite databases
get equivalent idempotent triggers on startup:

- timetable days `0..5` (Monday–Saturday), periods `>= 1`
- faculty availability days `0..6`, periods `>= 1`
- assignment submission status: `Pending | Submitted | Overdue | Completed`
- substitution status: `Pending | Approved | Rejected | Completed`
- notification type: known types plus generated `assignment_deadline_<n>h`
- notification/email log channel and status values
- `student_profiles.enrollment_date` is non-null

Uniqueness rules:

- one entry per `(timetable_id, day_of_week, period_number)`
- one submission per `(assignment_id, student_id)`
- one availability row per `(faculty_id, day_of_week, period_number)`
- one preference row per `user_id`

## 5. Migration policy

### Rust backend

- Migrations live in `backend-rust/migrations/` and are executed by
  `sqlx::migrate!` at startup.
- Migration names are sequential and forward-only: `001_initial.sql`,
  `002_indexes.sql`, `003_integrity_checks.sql`, `004_cascade_soft_delete.sql`.
- **Never edit an already-applied migration.** sqlx stores a checksum; editing
  an applied file breaks startup. Add a new migration instead.
- Every migration must be idempotent where SQLite allows it
  (`IF NOT EXISTS` for indexes/triggers), safe on a DB with existing data, and
  verified from both an empty database and the previous version.

### Python backend

- `Base.metadata.create_all()` creates tables for fresh databases.
- `ensure_indexes()` and `ensure_constraints()` are idempotent startup hooks in
  `app/core/database.py`, called from `app/main.py`. They add indexes, integrity
  triggers, and cascade triggers to databases created before those rules
  existed.
- `create_all()` does not alter existing tables. Do not rely on it for schema
  upgrades; add an idempotent hook or a migration file.
- Before moving to PostgreSQL, introduce a real migration tool (Alembic). The
  current SQLite hook is intentionally additive and dependency-free.

### Release checklist for a schema change

1. Write the change as a new migration/hook; never edit an applied migration.
2. Update both backends if the behaviour is shared.
3. Verify existing local data does not violate the new rule.
4. Run backend tests and compile checks.
5. Back up the production database before deployment.
6. Deploy, start the service, then verify indexes/triggers and a smoke API call.
7. Keep the backup until the next successful backup cycle.

## 6. Current implementation evidence

- `backend/app/core/database.py`: `ensure_indexes()` and `ensure_constraints()`
- `backend/app/main.py`: startup calls both hooks
- `backend-rust/migrations/002_indexes.sql`: unique/query indexes
- `backend-rust/migrations/003_integrity_checks.sql`: integrity triggers
- `backend-rust/migrations/004_cascade_soft_delete.sql`: cascade triggers
- `backend/tests/`: 48 passing tests cover the Python API flows
- `backend-rust/src/handlers/`: assignment/dashboard/notification handlers
  filter soft-deleted rows and scope data by authenticated user/role
