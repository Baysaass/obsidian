use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyMember {
    pub id: String,
    pub name: String,
    pub role: String,
    pub role_label: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyAccount {
    pub id: String,
    pub name: String,
    pub cls: String,
    pub desc: String,
    pub balance: i64,
    pub visibility: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptLineItem {
    pub name: String,
    pub qty: i64,
    pub price: i64,
    pub category: String,
    #[serde(default)]
    pub low_conf: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyTransaction {
    pub id: i64,
    pub date: String,
    pub member_id: String,
    #[serde(rename = "type")]
    pub tx_type: String,
    pub amount: i64,
    pub merchant: String,
    pub category: String,
    pub account_id: String,
    pub source: String,
    pub reimbursable: bool,
    #[serde(default)]
    pub ndsh: bool,
    #[serde(default)]
    pub items: Vec<ReceiptLineItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavingsGoal {
    pub id: i64,
    pub name: String,
    pub current: i64,
    pub target: i64,
    pub color: String,
    pub target_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecurringBill {
    pub id: i64,
    pub kind: String,
    pub name: String,
    pub amount: i64,
    pub day: i64,
    pub account_id: String,
    pub category: String,
    pub paid: bool,
    pub paused: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SafetyCondition {
    pub id: i64,
    pub label: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyState {
    pub members: Vec<FamilyMember>,
    pub accounts: Vec<FamilyAccount>,
    pub goals: Vec<SavingsGoal>,
    pub transactions: Vec<FamilyTransaction>,
    pub recurring_items: Vec<RecurringBill>,
    pub safety_conditions: Vec<SafetyCondition>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTransactionReq {
    pub date: String,
    pub member_id: String,
    #[serde(rename = "type")]
    pub tx_type: String,
    pub amount: i64,
    pub merchant: String,
    pub category: String,
    pub account_id: String,
    pub source: String,
    #[serde(default)]
    pub reimbursable: bool,
    #[serde(default)]
    pub ndsh: bool,
    #[serde(default)]
    pub items: Vec<ReceiptLineItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DepositGoalReq {
    pub amount: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMemberReq {
    pub name: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryItem {
    pub id: String,
    pub parent_id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub cat_type: i64,
    pub icon: String,
    pub icon_type: i64,
    pub color: String,
    pub comment: String,
    pub display_order: i64,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductCatalogEntry {
    pub id: i64,
    pub item_name: String,
    pub normalized_name: String,
    pub category: String,
    pub store_name: String,
    pub price: i64,
    pub qty: i64,
    pub purchased_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductSummary {
    pub item_name: String,
    pub category: String,
    pub latest_price: i64,
    pub min_price: i64,
    pub max_price: i64,
    pub avg_price: i64,
    pub last_store: String,
    pub last_date: String,
    pub purchase_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsightAlert {
    pub kind: String,
    pub severity: String,
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpcomingBillInfo {
    pub name: String,
    pub amount: i64,
    pub day: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CashflowForecast {
    pub upcoming_total: i64,
    pub living_balance: i64,
    pub shortfall: i64,
    pub upcoming_bills: Vec<UpcomingBillInfo>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsightsResponse {
    pub alerts: Vec<InsightAlert>,
    pub cashflow_forecast: CashflowForecast,
}
