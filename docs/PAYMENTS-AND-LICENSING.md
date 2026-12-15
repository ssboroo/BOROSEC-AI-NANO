# Mongolia subscriptions, QPay and bank transfer

## Commercial plans (initial proposal)
- FREE: 0 MNT, perpetual, basic protection remains enabled.
- PRO: 9,900 MNT/month, 1 device.
- FAMILY: 19,900 MNT/month, up to 3 devices.
- BUSINESS: 49,900 MNT/month, up to 10 devices.

Prices are proposed launch prices, not validated market prices. Review tax, eBarimt, refunds and consumer terms before taking live payments.

## QPay flow
1. Authenticated customer creates an order on the license backend.
2. Backend creates a unique invoice using the official QPay Merchant API.
3. Desktop displays QR/payment details returned by the backend.
4. QPay callback is treated only as a notification.
5. Backend verifies payment status server-to-server and checks invoice ID, order ID, amount and currency.
6. A database transaction marks the invoice paid and issues a signed entitlement exactly once.
7. Desktop polls or receives the updated entitlement and verifies the Ed25519 signature.

Do not assume QR invoice payments are automatically recurring. The initial subscription is a monthly renewal reminder + a new customer-approved payment each month.

## Bank transfer flow
- Generate a unique order reference and show the merchant bank account.
- Customer includes the order reference in the transfer description.
- Admin reconciles against an official bank statement/API, amount and sender details.
- Admin approval is recorded with operator ID, timestamp and evidence reference.
- Only then mark paid and issue a license.
- A screenshot uploaded by a customer is not sufficient proof of payment.

## License policy
- Signed entitlement includes license ID, plan, device limit, issue time, expiry time and grace policy.
- Private signing key remains server-side in a protected secret store.
- Client contains only the public verification key.
- FREE protections continue after PRO expiry.
- Paid-only features stop after expiry and a documented grace period.
- Provide device release, device replacement, refund and cancellation workflows.

## Required before production
- QPay merchant credentials and approved invoice code.
- QPay sandbox tests for success, failure, timeout, duplicate callback and refund.
- Bank reconciliation process and accounting approval.
- Terms of service, privacy notice, refund/cancellation policy and eBarimt/tax review.
