use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;

use crate::config::billing::Billing;
use crate::models::{Plan, User};

#[model]
pub struct Company {
    pub id: u64,
    pub name: String,
    pub document: Option<String>,
    pub trial_ends_on: Date,
    pub paid_until: Option<Date>,
    #[serde(skip)]
    pub appmax_customer_id: Option<i64>,
    pub auto_renew_plan: Option<Plan>,
    #[serde(skip)]
    pub card_token: Option<String>,
    pub card_last_digits: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub users: HasMany<User>,
}

#[factory(Company)]
pub struct CompanyFactory;

impl CompanyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Company> {
        create!(Company {
            name: fake.company(),
            trial_ends_on: laravel::time::today().saturating_add(14.days()),
        })
    }
}

impl CompanyFactory {
    /// A company whose trial ended `days` days ago without any payment.
    pub fn expired(self, days: i64) -> Self {
        self.state(move |company, _| company.trial_ends_on(laravel::time::today().saturating_sub(days.days())))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionStatus {
    Trial,
    Active,
    PastDue,
    Blocked,
}

/// Where a company stands with its subscription on a given day.
#[derive(Debug, Clone, Serialize)]
pub struct Subscription {
    pub status: SubscriptionStatus,
    pub access_until: Date,
    pub blocks_on: Date,
    pub days_left: i64,
    pub read_only: bool,
}

impl Company {
    /// The last day the company has paid for, or the end of its trial if that comes later.
    pub fn access_until(&self) -> Date {
        match self.paid_until {
            Some(paid_until) if paid_until > self.trial_ends_on => paid_until,
            _ => self.trial_ends_on,
        }
    }

    pub fn subscription(&self, today: Date) -> Subscription {
        let grace_days = laravel::config().section::<Billing>().grace_days;
        let access_until = self.access_until();
        let blocks_on = access_until.saturating_add((grace_days + 1).days());

        let status = if today <= access_until {
            match self.paid_until {
                Some(paid_until) if paid_until >= today => SubscriptionStatus::Active,
                _ => SubscriptionStatus::Trial,
            }
        } else if today < blocks_on {
            SubscriptionStatus::PastDue
        } else {
            SubscriptionStatus::Blocked
        };

        Subscription {
            status,
            access_until,
            blocks_on,
            days_left: (access_until - today).get_days().into(),
            read_only: status == SubscriptionStatus::Blocked,
        }
    }
}

pub struct CompanyPolicy;

#[policy]
impl CompanyPolicy {
    pub fn update(user: &User) -> bool {
        user.is_owner()
    }

    pub fn delete(user: &User) -> bool {
        user.is_owner()
    }
}
