"""BOROSEC subscription API scaffold.

Payment callbacks must be verified server-to-server before any license is issued.
Never trust a browser redirect or client-supplied "paid" flag.
"""
from datetime import datetime, timezone
from enum import Enum
from typing import Optional
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel, Field

app = FastAPI(title="BOROSEC NANO License API", version="0.1.0")


class Plan(str, Enum):
    FREE = "FREE"
    PRO = "PRO"
    FAMILY = "FAMILY"
    BUSINESS = "BUSINESS"


class PlanInfo(BaseModel):
    plan: Plan
    monthly_price_mnt: int
    device_limit: int
    features: list[str]


PLANS = {
    Plan.FREE: PlanInfo(plan=Plan.FREE, monthly_price_mnt=0, device_limit=1,
        features=["manual_scan", "basic_usb_scan", "defender_status"]),
    Plan.PRO: PlanInfo(plan=Plan.PRO, monthly_price_mnt=9900, device_limit=1,
        features=["real_time_monitoring", "advanced_reports", "ai_analyst"]),
    Plan.FAMILY: PlanInfo(plan=Plan.FAMILY, monthly_price_mnt=19900, device_limit=3,
        features=["real_time_monitoring", "advanced_reports", "ai_analyst", "multi_device"]),
    Plan.BUSINESS: PlanInfo(plan=Plan.BUSINESS, monthly_price_mnt=49900, device_limit=10,
        features=["real_time_monitoring", "advanced_reports", "ai_analyst", "central_dashboard"]),
}


class CheckoutRequest(BaseModel):
    plan: Plan
    device_fingerprint: str = Field(min_length=32, max_length=128)
    payment_method: str = Field(pattern="^(QPAY|BANK_TRANSFER)$")


class CheckoutResponse(BaseModel):
    order_id: str
    status: str
    plan: Plan
    amount_mnt: int
    message: str


@app.get("/health")
def health():
    return {"status": "ok", "service": "borosec-license-api", "time": datetime.now(timezone.utc)}


@app.get("/api/v1/plans", response_model=list[PlanInfo])
def list_plans():
    return list(PLANS.values())


@app.post("/api/v1/checkout", response_model=CheckoutResponse)
def create_checkout(request: CheckoutRequest):
    """Placeholder only: connect QPay Merchant V2 or bank reconciliation before production."""
    if request.plan == Plan.FREE:
        raise HTTPException(status_code=400, detail="FREE plan does not require checkout")
    # Deliberately do not fabricate a payment URL or mark an order paid.
    raise HTTPException(
        status_code=501,
        detail="Payment provider is not configured. Configure verified QPay credentials or bank reconciliation first."
    )


@app.get("/api/v1/subscriptions/{subscription_id}")
def get_subscription(subscription_id: str):
    # Replace with authenticated PostgreSQL-backed lookup.
    raise HTTPException(status_code=501, detail="Subscription storage is not configured")


@app.get("/api/v1/license/{license_id}")
def get_license(license_id: str):
    # Production implementation must return an Ed25519-signed license payload.
    raise HTTPException(status_code=501, detail="Signed license issuance is not configured")
