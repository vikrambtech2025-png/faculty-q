from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from contextlib import asynccontextmanager
from app.core.database import engine, Base, ensure_indexes, ensure_constraints
from app.routers import auth, admin, timetable, substitution, assignment, notification, dashboard
from app.services.scheduler import start_scheduler, stop_scheduler

Base.metadata.create_all(bind=engine)
ensure_indexes()
ensure_constraints()

@asynccontextmanager
async def lifespan(app: FastAPI):
    from app.core.config import settings
    if not settings.SECRET_KEY:
        raise RuntimeError("SECRET_KEY environment variable must be set. Generate one with: python -c \"import secrets; print(secrets.token_hex(32))\"")
    for w in settings.security_warnings:
        print(f"WARNING: {w}")
    start_scheduler()
    yield
    stop_scheduler()

app = FastAPI(title="FACULTY Q API", version="1.0.0", docs_url="/docs", lifespan=lifespan)

import os
allowed_origins = os.getenv("ALLOWED_ORIGINS", "http://localhost:3000,http://localhost:8080").split(",")
app.add_middleware(
    CORSMiddleware,
    allow_origins=[o.strip() for o in allowed_origins],
    allow_credentials=True,
    allow_methods=["GET", "POST", "PUT", "DELETE"],
    allow_headers=["Authorization", "Content-Type"],
)

app.include_router(auth.router)
app.include_router(admin.router)
app.include_router(timetable.router)
app.include_router(substitution.router)
app.include_router(assignment.router)
app.include_router(notification.router)
app.include_router(dashboard.router)

@app.get("/")
def root():
    return {"app": "FACULTY Q", "status": "running", "docs": "/docs"}

@app.get("/health")
def health():
    return {"status": "ok"}