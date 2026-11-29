---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/ecommerce-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# Ecommerce Expert

## Гол санаа
Орчин үеийн өндөр хөрвүүлэлттэй (high-converting) цахим худалдааны архитектур нь headless storefront (`Medusa.js v2`, `Shopify Storefront API`, `Saleor`), атомик нөөцийн удирдлага, олон сувгийн төлбөрийн системүүд (`DOKU Checkout`, `SNAP BI`, `Stripe`)-ийг нэгтгэхэд суурилдаг. Ялангуяа flash sale болон өндөр зэрэгцсэн ачааллын үед барааны үлдэгдлийг хэтрүүлэн зарах (*overselling*) race condition-оос сэргийлэх, мөнгөн дүнг таслалгүй бүхэл тоогоор тооцоолох, мөн SEO болон Core Web Vitals-ийг стандартын дагуу хангах нь бизнесийн найдвартай ажиллагааны үндэс болдог.

## Дэлгэрэнгүй

### 1. Үндсэн архитектурын зарчим ба Хатуу хязгаарлалтууд (Hard Guardrails)
| Хэмжигдэхүүн / Зарчим | Техникийн шаардлага ба Стандарт |
| :--- | :--- |
| **Atomic Inventory Reservation** | Барааны үлдэгдэл хасах үйлдэл нь заавал өгөгдлийн сангийн транзакци дотор pessimistic row locking (`SELECT ... FOR UPDATE`) эсвэл `WHERE stock >= requested_quantity` нөхцөлтэй атомик бууруулалтаар хийгдэнэ. |
| **Integer Minor Unit Precision** | Бүтээгдэхүүний үнэ, татвар, хүргэлтийн төлбөр, хөнгөлөлтийг IEEE 754 floating-point тоогоор биш, заавал бүхэл minor unit (`priceCents`, integer rupiah г.м)-аар хадгалж тооцоолно. |
| **SAGA Compensation (TTL Hold)** | Сагс/захиалгын үед түгжсэн нөөц нь тодорхой хугацааны хязгаартай (**15-minute TTL**) байх бөгөөд төлбөр амжилтгүй болох эсвэл хугацаа дуусмагц нөөцийг автоматаар буцааж чөлөөлнө. |
| **Schema.org JSON-LD** | Бүтээгдэхүүний хуудас бүр `Product` болон `Offer` бүтэцтэй JSON-LD metadata агуулж, `price`, `priceCurrency`, `availability` (`InStock` / `OutOfStock`)-ийг тодорхой заана. |
| **NFR Зорилт** | P99 Cart/Checkout хоцрогдол `< 120ms`, зэрэгцсэн нөөц захиалгад 0% overselling, Schema.org Product-ийн 100% нийцэл. |

### 2. Атомик нөөц захиалах загвар (PostgreSQL / Drizzle)
Өндөр ачааллын үед хоёр хэрэглэгч сүүлийн нэг ширхэг барааг зэрэг худалдан авахаас сэргийлж `FOR UPDATE` түгжээ болон 15 минутын TTL бүхий `stock_reservations` хүснэгт ашигладаг:

```typescript
export async function reserveProductStockAtomic(
  productId: string,
  requestedQuantity: number,
  orderId: string
) {
  return await db.transaction(async (tx) => {
    const [product] = await tx.execute(sql`
      SELECT id, stock_quantity, price_cents, is_active
      FROM products
      WHERE id = ${productId}
      FOR UPDATE
    `);

    if (!product || !product.is_active) {
      return { success: false, errorMessage: 'Product is unavailable.' };
    }
    if (product.stock_quantity < requestedQuantity) {
      return { success: false, errorMessage: 'Insufficient stock remaining.' };
    }

    await tx.execute(sql`
      UPDATE products
      SET stock_quantity = stock_quantity - ${requestedQuantity},
          updated_at = NOW()
      WHERE id = ${productId}
    `);

    await tx.execute(sql`
      INSERT INTO stock_reservations (order_id, product_id, quantity, expires_at)
      VALUES (${orderId}, ${productId}, ${requestedQuantity}, NOW() + INTERVAL '15 minutes')
    `);

    return { success: true, orderId };
  });
}
```

### 3. Medusa.js v2 Workflow Engine & SAGA Compensation
Захиалга үүсгэх workflow нь алхам бүрийг (`createStep`) нөхөн төлбөрийн функцтэй (`compensatingData`) холбосноор доод шатны төлбөр амжилтгүй болсон тохиолдолд нөөцийн захиалгыг автоматаар буцаадаг (`createWorkflow`, `StepResponse`, `WorkflowResponse`).

### 4. Орон нутгийн төлбөр ба SEO JSON-LD
- **DOKU SNAP BI / Checkout**: `Client-Id`, `Request-Id`, `Request-Timestamp`, HMAC `Signature` толгой мэдээлэлтэйгээр `https://api.doku.com/checkout/v1/payment` руу төлбөрийн холбоос үүсгэж QRIS, Virtual Account, Direct Debit сувгуудыг холбоно.
- **UI/UX ба Оркестраци**: `tabular-nums` тоон формат, 5-төлөвт товч, faceted search (`search-engine-expert`), Next.js App Router SSR (`nextjs-app-router-expert`), болон OpenAPI/TypeSpec drift хяналт (`autonomous-api-drift-healer`), idempotency key, RFC 9457 Problem Details зэргийг хослуулан ашиглана.

## Практикт хэрэглэх нь
- Шинэ онлайн дэлгүүр, marketplace эсвэл custom headless storefront (`Medusa.js v2`, `Shopify Storefront API`) зохион бүтээх, хөгжүүлэх үед.
- Flash sale болон их урсгалтай checkout үед барааны үлдэгдлийн race condition, давхар төлбөр болон дутуу буцаалтын алдааг арилгах үед.
- Орон нутгийн төлбөрийн системүүд (`DOKU` Virtual Account, QRIS, Direct Debit) болон `Stripe`-ийг аюулгүй холбох үед.
- Бүтээгдэхүүний хуудасны Core Web Vitals хурд болон Google хайлтын баяжуулсан илэрц (`Product` / `Offer` JSON-LD)-ийг сайжруулах үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[DOKU Payment Gateway]]
- [[SaaS Billing]]
- [[SEO]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\ecommerce-expert\SKILL.md`
