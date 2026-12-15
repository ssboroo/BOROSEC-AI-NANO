from fastapi.testclient import TestClient

from server.app.main import app

client = TestClient(app)


def test_health_endpoint_reports_service():
    response = client.get("/health")
    assert response.status_code == 200
    body = response.json()
    assert body["status"] == "ok"
    assert body["service"] == "borosec-license-api"


def test_plans_are_available_and_have_non_negative_prices():
    response = client.get("/api/v1/plans")
    assert response.status_code == 200
    plans = response.json()
    assert {plan["plan"] for plan in plans} == {"FREE", "PRO", "FAMILY", "BUSINESS"}
    assert all(plan["monthly_price_mnt"] >= 0 for plan in plans)
    assert all(plan["device_limit"] >= 1 for plan in plans)


def test_free_plan_cannot_start_paid_checkout():
    response = client.post(
        "/api/v1/checkout",
        json={
            "plan": "FREE",
            "device_fingerprint": "a" * 64,
            "payment_method": "QPAY",
        },
    )
    assert response.status_code == 400


def test_paid_checkout_is_not_falsely_marked_as_paid():
    response = client.post(
        "/api/v1/checkout",
        json={
            "plan": "PRO",
            "device_fingerprint": "b" * 64,
            "payment_method": "QPAY",
        },
    )
    assert response.status_code == 501
    assert "not configured" in response.json()["detail"].lower()


def test_checkout_rejects_invalid_payment_method():
    response = client.post(
        "/api/v1/checkout",
        json={
            "plan": "PRO",
            "device_fingerprint": "c" * 64,
            "payment_method": "UNSAFE",
        },
    )
    assert response.status_code == 422


def test_subscription_and_license_are_not_fabricated():
    assert client.get("/api/v1/subscriptions/test-id").status_code == 501
    assert client.get("/api/v1/license/test-id").status_code == 501
