import pytest, os, sys
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
os.environ["DATABASE_URL"] = "sqlite:///./test_facultyq.db"
from app.core.database import engine, Base, SessionLocal
from app.main import app
from fastapi.testclient import TestClient
from app.core.security import hash_password
from app.models.user import User, Role
from app.models.academic import Department, AcademicYear, Semester, Subject, Class, Section, Classroom
from app.models.faculty import FacultyProfile
from app.models.student import StudentProfile
from datetime import date

@pytest.fixture(scope="session", autouse=True)
def setup_db():
    Base.metadata.create_all(bind=engine)
    db = SessionLocal()
    # Roles
    for name in ["admin", "faculty", "student"]:
        if not db.query(Role).filter(Role.name == name).first():
            db.add(Role(name=name))
    db.commit()
    admin_role = db.query(Role).filter(Role.name == "admin").first()
    faculty_role = db.query(Role).filter(Role.name == "faculty").first()
    student_role = db.query(Role).filter(Role.name == "student").first()
    # Department
    dept = Department(name="Computer Science & Engineering", code="CSE", description="CSE")
    db.add(dept); db.commit(); db.refresh(dept)
    # Academic year & semester
    ay = AcademicYear(name="2026-2027", start_date=date(2026,7,1), end_date=date(2027,6,30))
    db.add(ay); db.commit(); db.refresh(ay)
    sem = Semester(academic_year_id=ay.id, name="Semester 1", start_date=date(2026,7,1), end_date=date(2026,12,31))
    db.add(sem); db.commit(); db.refresh(sem)
    # Class & Section
    cls = Class(name="B.Tech CSE", department_id=dept.id, academic_year_id=ay.id)
    db.add(cls); db.commit(); db.refresh(cls)
    sec = Section(class_id=cls.id, name="A")
    db.add(sec); db.commit(); db.refresh(sec)
    # Subjects
    for name, code in [("Data Structures", "DS"), ("Operating Systems", "OS")]:
        s = Subject(name=name, code=code, department_id=dept.id, credits=4)
        db.add(s)
    db.commit()
    # Classrooms
    for rn, fl in [("101", 1), ("102", 1)]:
        db.add(Classroom(room_number=rn, floor=fl, capacity=60))
    db.commit()
    # Admin user
    admin = User(email="admin@facultyq.com", password_hash=hash_password("admin123"),
                 first_name="Admin", last_name="User", is_active=True, is_verified=True)
    admin.roles.append(admin_role)
    db.add(admin)
    # Faculty user
    fu = User(email="faculty1@facultyq.com", password_hash=hash_password("faculty123"),
              first_name="Alice", last_name="Johnson", is_active=True, is_verified=True)
    fu.roles.append(faculty_role)
    db.add(fu); db.flush()
    fp = FacultyProfile(user_id=fu.id, employee_id="FAC001", department_id=dept.id,
                        designation="Assistant Professor", qualification="Ph.D")
    db.add(fp)
    # Student user
    su = User(email="student1@facultyq.com", password_hash=hash_password("student123"),
              first_name="Charlie", last_name="Brown", is_active=True, is_verified=True)
    su.roles.append(student_role)
    db.add(su); db.flush()
    sp = StudentProfile(user_id=su.id, roll_number="STU001", class_id=cls.id,
                        section_id=sec.id, semester_id=sem.id)
    db.add(sp)
    db.commit()
    db.close()
    yield
    Base.metadata.drop_all(bind=engine)
    import time
    for _ in range(5):
        try:
            if os.path.exists("test_facultyq.db"):
                os.remove("test_facultyq.db")
            break
        except PermissionError:
            time.sleep(0.5)

@pytest.fixture
def client():
    return TestClient(app)

@pytest.fixture
def admin_token(client):
    r = client.post("/api/auth/login", json={"email": "admin@facultyq.com", "password": "admin123"})
    assert r.status_code == 200
    return r.json()["access_token"]

@pytest.fixture
def faculty_token(client):
    r = client.post("/api/auth/login", json={"email": "faculty1@facultyq.com", "password": "faculty123"})
    assert r.status_code == 200
    return r.json()["access_token"]

@pytest.fixture
def student_token(client):
    r = client.post("/api/auth/login", json={"email": "student1@facultyq.com", "password": "student123"})
    assert r.status_code == 200
    return r.json()["access_token"]