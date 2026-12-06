#[derive(Debug, snafu::Snafu)]
pub enum Error {
    // ynab-api error types don't implement Error, so can't use the
    // auto-source behavior
    #[snafu(display("failed to update transactions: {}", source_msg))]
    UpdateTransactions { source_msg: String },

    #[snafu(display("failed to get plans: {}", source_msg))]
    GetPlans { source_msg: String },

    #[snafu(display("failed to get plan {}: {}", id, source_msg))]
    GetPlanById { id: String, source_msg: String },
}

pub type Result<T> = std::result::Result<T, Error>;

pub struct Client {
    configuration: ynab_api::apis::configuration::Configuration,
    rt: tokio::runtime::Runtime,
}

impl Client {
    pub fn new(key: &str) -> Self {
        let mut configuration =
            ynab_api::apis::configuration::Configuration::new();
        configuration.bearer_access_token = Some(key.to_string());
        Self {
            configuration,
            rt: tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap(),
        }
    }

    pub fn default_plan(&self) -> Result<ynab_api::models::PlanDetail> {
        let plan_id = self
            .rt
            .block_on(ynab_api::apis::plans_api::get_plans(
                &self.configuration,
                None,
            ))
            .map_err(|e| Error::GetPlans {
                source_msg: format!("{:?}", e),
            })?
            .data
            .plans
            .first()
            .ok_or_else(|| Error::GetPlans {
                source_msg: "no plans found".to_string(),
            })?
            .id
            .to_string();
        Ok(*self
            .rt
            .block_on(ynab_api::apis::plans_api::get_plan_by_id(
                &self.configuration,
                &plan_id,
                None,
            ))
            .map_err(|e| Error::GetPlanById {
                id: plan_id,
                source_msg: format!("{:?}", e),
            })?
            .data
            .plan)
    }

    pub fn update_transactions(
        &self,
        plan_id: &str,
        transactions: ynab_api::models::PatchTransactionsWrapper,
    ) -> Result<()> {
        self.rt
            .block_on(ynab_api::apis::transactions_api::update_transactions(
                &self.configuration,
                plan_id,
                transactions,
            ))
            .map(|_| ())
            .map_err(|e| Error::UpdateTransactions {
                source_msg: format!("{:?}", e),
            })
    }
}
