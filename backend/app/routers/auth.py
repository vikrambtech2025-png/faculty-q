from fastapi import APIRouter, Depends, HTTPException, status
from sqlalchemy.orm import Session
from app.core.database import get_db
from app.core.security import hash_password, verify_password, create_access_token, create_refresh_token, decode_token
from app.core.deps import get_current_user
from app.models.user import User, Role
from app.schemas.auth import LoginRequest, TokenResponse, UserResponse, RefreshRequest
from pydantic import BaseModel

router = APIRouter(prefix="/api/auth", tags=["auth"])


class SetupRequest(BaseModel):
    email: str
    password: str
    first_name: str = "Admin"
    last_name: str = "User"


@router.post("/setup")
def setup(req: SetupRequest, db: Session = Depends(get_db)):
    """Create the first admin. Refuses to run once an admin already exists."""
    admin_role = db.query(Role).filter(Role.name == "admin").first()
    if not admin_role:
        raise HTTPException(400, "Admin role missing - run seed.py first")
    existing = db.query(User).join(User.roles).filter(Role.name == "admin").first()
    if existing:
        raise HTTPException(403, "Admin already set up")
    user = User(
        email=req.email, password_hash=hash_password(req.password),
        first_name=req.first_name, last_name=req.last_name,
        is_active=True, is_verified=True,
    )
    user.roles.append(admin_role)
    db.add(user)
    db.commit()
    db.refresh(user)
    return {"id": str(user.id), "email": user.email}

@router.post("/login", response_model=TokenResponse)
def login(req: LoginRequest, db: Session = Depends(get_db)):
    user = db.query(User).filter(User.email == req.email).first()
    if not user or not verify_password(req.password, user.password_hash):
        raise HTTPException(status_code=status.HTTP_401_UNAUTHORIZED, detail="Invalid email or password")
    if not user.is_active:
        raise HTTPException(status_code=status.HTTP_403_FORBIDDEN, detail="Account deactivated")
    roles = [r.name for r in user.roles]
    access = create_access_token({"sub": str(user.id), "roles": roles})
    refresh = create_refresh_token({"sub": str(user.id)})
    return TokenResponse(
        access_token=access,
        refresh_token=refresh,
        user=UserResponse(id=user.id, email=user.email, first_name=user.first_name,
                          last_name=user.last_name, roles=roles, is_active=user.is_active),
    )

@router.post("/refresh", response_model=TokenResponse)
def refresh(req: RefreshRequest, db: Session = Depends(get_db)):
    payload = decode_token(req.refresh_token)
    if not payload or payload.get("type") != "refresh":
        raise HTTPException(status_code=status.HTTP_401_UNAUTHORIZED, detail="Invalid refresh token")
    from uuid import UUID as PyUUID
    try:
        uid = PyUUID(payload.get("sub"))
    except (ValueError, TypeError):
        raise HTTPException(status_code=status.HTTP_401_UNAUTHORIZED, detail="Invalid token")
    user = db.query(User).filter(User.id == uid).first()
    if not user or not user.is_active:
        raise HTTPException(status_code=status.HTTP_401_UNAUTHORIZED, detail="User not found")
    roles = [r.name for r in user.roles]
    access = create_access_token({"sub": str(user.id), "roles": roles})
    new_refresh = create_refresh_token({"sub": str(user.id)})
    return TokenResponse(
        access_token=access, refresh_token=new_refresh,
        user=UserResponse(id=user.id, email=user.email, first_name=user.first_name,
                          last_name=user.last_name, roles=roles, is_active=user.is_active),
    )

@router.get("/me", response_model=UserResponse)
def me(user: User = Depends(get_current_user)):
    return UserResponse(id=user.id, email=user.email, first_name=user.first_name,
                        last_name=user.last_name, roles=[r.name for r in user.roles],
                        is_active=user.is_active)