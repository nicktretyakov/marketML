use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EntityId(pub Uuid);

impl EntityId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
    
    pub fn parse(s: &str) -> Result<Self, String> {
        Uuid::parse_str(s).map(Self).map_err(|e| e.to_string())
    }
}

impl Default for EntityId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Money {
    amount: i64,
    currency: Currency,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Currency {
    USD,
    EUR,
    RUB,
}

impl Money {
    pub fn new(amount: f64, currency: Currency) -> Self {
        Self {
            amount: (amount * 100.0) as i64,
            currency,
        }
    }
    
    pub fn amount(&self) -> f64 {
        self.amount as f64 / 100.0
    }
    
    pub fn currency(&self) -> &Currency {
        &self.currency
    }
    
    pub fn try_new(amount: f64, currency: Currency) -> Result<Self, String> {
        if amount < 0.0 {
            return Err("Amount cannot be negative".to_string());
        }
        Ok(Self::new(amount, currency))
    }
    
    pub fn add(&self, other: &Money) -> Result<Money, String> {
        if self.currency != other.currency {
            return Err("Currency mismatch".to_string());
        }
        Ok(Money {
            amount: self.amount + other.amount,
            currency: self.currency.clone(),
        })
    }
    
    pub fn apply_discount(&self, percent: f64) -> Money {
        let discount_factor = 1.0 - (percent / 100.0);
        Money {
            amount: (self.amount as f64 * discount_factor) as i64,
            currency: self.currency.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Discount {
    percentage: f64,
    valid_from: chrono::DateTime<chrono::Utc>,
    valid_until: chrono::DateTime<chrono::Utc>,
    is_active: bool,
}

impl Discount {
    pub fn new(percentage: f64, days_valid: i64) -> Result<Self, String> {
        if !(0.0..=100.0).contains(&percentage) {
            return Err("Discount must be between 0 and 100".to_string());
        }
        
        let now = chrono::Utc::now();
        Ok(Self {
            percentage,
            valid_from: now,
            valid_until: now + chrono::Duration::days(days_valid),
            is_active: true,
        })
    }
    
    pub fn is_valid(&self) -> bool {
        let now = chrono::Utc::now();
        self.is_active && now >= self.valid_from && now <= self.valid_until
    }
    
    pub fn percentage(&self) -> f64 {
        self.percentage
    }
    
    pub fn deactivate(&mut self) {
        self.is_active = false;
    }
}