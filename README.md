# FACULTY Q — Smart Faculty Scheduling and Reminder System

Full-stack academic management platform: Admin, Faculty, and Student dashboards.

## Tech Stack
- **Backend:** Python 3.12, FastAPI, SQLAlchemy, PostgreSQL, JWT
- **Frontend:** Flutter (web + mobile)
- **Database:** PostgreSQL 16
- **Cache/Queue:** Redis 7
- **Deployment:** Docker Compose

## Quick Start (Windows)

### 1. Start backend + database
```bash
cd D:\FacultyQ
docker compose up -d
```

### 2. Seed database
```bash
cd backend
pip install -r requirements.txt
python seed.py
```

### 3. Run backend locally (without Docker)
```bash
cd backend
pip install -r requirements.txt
uvicorn app.main:app --reload --port 8000
```

### 4. Run Flutter frontend
```bash
cd frontend
flutter pub get
flutter run -d chrome          # web
flutter run -d <device_id>     # mobile
```

## First Admin (no demo users are seeded)
1. Seed structure only: `cd backend && python seed.py`
2. Create the admin once: `POST /api/auth/setup` with
   `{"email":"admin@yourcollege.edu","password":"<strong-password>","first_name":"Admin","last_name":"User"}`
   (both backends refuse a second admin).
3. Log in as admin, then create faculty and student accounts from the Admin panel or
   `POST /api/admin/faculty` / `POST /api/admin/students`.
4. Upload a timetable CSV before assigning substitutions or creating assignments —
   those flows use real subject/class/period IDs from the timetable.

## API Docs
Open http://localhost:8000/docs after starting the backend.

## Data lifecycle and migrations
Read [docs/DATA_LIFECYCLE_AND_MIGRATIONS.md](docs/DATA_LIFECYCLE_AND_MIGRATIONS.md) before changing the schema or deleting records. Soft-delete flags are used for user-facing records; hard deletes cascade only to dependent rows, and audit email logs are retained. Python applies idempotent indexes/integrity/cascade triggers at startup; Rust uses forward-only sqlx migrations. Never edit an already-applied migration.

## Timetable Period Timer
The Timetable tab embeds the standalone Period Timer UI and behaviour:
- Day chips (Mon-Sat) with editable period rows: name, AM/PM start/end time, subject and faculty
- Bottom buttons **Edit Periods** (Save & Schedule / Cancel) and **Schedule Alarms**; local edits persist on-device, **Sync from server** re-imports the uploaded timetable
- Weekly **buzzer** alarm at every class start plus a buzzer reminder 5 minutes before; empty timetable slots are skipped
- First-run dialog requests exact-alarm access and asks you to disable battery optimization; alarms are local and work offline
- Editing, **Sync from server**, and alarm scheduling are faculty-only; students and admins get a read-only timetable. Local edits are stored per signed-in account.

Use the AppBar **Week view** toggle to switch back to the original six-day timetable grid.

## Phase 1 (Foundation) — Complete
- JWT auth with 3 roles (admin/faculty/student)
- All 24 DB tables with proper relationships and integrity indexes
- Admin: create faculty/student, dashboard stats
- Faculty: today's timetable view
- Student: today's timetable view
- Notification preferences + unread count
- Assignments: CRUD + student view
- Substitutions: available faculty lookup, create, approve/reject
- Docker Compose (Postgres + Redis + backend)
- Structure-only seed; no demo accounts

## Next Phases
- Phase 2: Timetable upload (CSV/Excel), versioning, conflict detection
- Phase 3: 5-min class reminders (APScheduler), faculty availability, substitutions
- Phase 4: Assignments/projects with deadline reminders (24h/12h/1h)
- Phase 5: Full dashboards, notification service, email, tests, deployment