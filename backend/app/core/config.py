import os
from pydantic_settings import BaseSettings

class Settings(BaseSettings):
    DATABASE_URL: str = os.getenv("DATABASE_URL", "sqlite:///./facultyq.db")
    REDIS_URL: str = os.getenv("REDIS_URL", "redis://localhost:6379/0")
    SECRET_KEY: str = os.getenv("SECRET_KEY", "dev-secret-key-change-in-production")

    @property
    def is_production_ready(self) -> bool:
        return self.SECRET_KEY != "dev-secret-key-change-in-production" and self.SMTP_HOST != ""

    @property
    def security_warnings(self) -> list:
        warnings = []
        if self.SECRET_KEY == "dev-secret-key-change-in-production":
            warnings.append("SECRET_KEY is using default value - change in production!")
        if not self.SMTP_HOST:
            warnings.append("SMTP not configured - email notifications disabled")
        return warnings
    ALGORITHM: str = "HS256"
    ACCESS_TOKEN_EXPIRE_MINUTES: int = 30
    REFRESH_TOKEN_EXPIRE_DAYS: int = 7
    SMTP_HOST: str = os.getenv("SMTP_HOST", "")
    SMTP_PORT: int = int(os.getenv("SMTP_PORT", "587"))
    SMTP_USER: str = os.getenv("SMTP_USER", "")
    SMTP_PASSWORD: str = os.getenv("SMTP_PASSWORD", "")

    class Config:
        env_file = ".env"

settings = Settings()