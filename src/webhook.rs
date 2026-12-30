use crate::config::validate_path_id;
use crate::error::Result;
use crate::types::{CreateWebhookRequest, EditWebhookRequest, ToggleWebhookRequest, Webhook};
use crate::Helius;

use reqwest::{Method, Url};
use serde_json::{json, Value};

impl Helius {
    /// Creates a webhook given account addresses
    ///
    /// # Arguments
    /// * `request` - A `CreateWebhookRequest` containing the relevant webhook parameters for creation such as the webhook url and type
    ///
    /// # Returns
    /// A `Result` wrapping a `Webhook` if the webhook is successfully created, or a `HeliusError` if creation fails
    pub async fn create_webhook(&self, request: CreateWebhookRequest) -> Result<Webhook> {
        let api_key = self.config.require_api_key("webhook operations")?;
        let url: String = format!("{}v0/webhooks?api-key={}", self.config.endpoints.api, api_key.as_str());
        let parsed_url: Url = Url::parse(&url)?;

        self.rpc_client
            .handler
            .send(Method::POST, parsed_url, Some(&request))
            .await
    }

    /// Edits a Helius webhook programmatically
    ///
    /// # Arguments
    /// * `request` - An `EditWebhookRequest` containing the parameters to be updated for a given webhook
    ///
    /// # Returns
    /// A `Result` wrapping the updated `Webhook`, or a `HeliusError` if the edit request fails
    pub async fn edit_webhook(&self, request: EditWebhookRequest) -> Result<Webhook> {
        let webhook_id = validate_path_id(&request.webhook_id, "webhook_id")?;
        let api_key = self.config.require_api_key("webhook operations")?;
        let url: String = format!(
            "{}v0/webhooks/{}?api-key={}",
            self.config.endpoints.api,
            webhook_id,
            api_key.as_str()
        );
        let parsed_url: Url = Url::parse(&url)?;

        self.rpc_client
            .handler
            .send(Method::PUT, parsed_url, Some(&request))
            .await
    }

    /// Appends a set of addresses to a given webhook
    ///
    /// # Arguments
    /// * `webhook_id` - The ID of the webhook to be updated
    /// * `new_addresses` - A slice of strings representing the new account addresses to be added to the given webhook
    ///
    /// # Returns
    /// A `Result` containing the updated `Webhook` object
    pub async fn append_addresses_to_webhook(&self, webhook_id: &str, new_addresses: &[String]) -> Result<Webhook> {
        let mut webhook: Webhook = self.get_webhook_by_id(webhook_id).await?;
        webhook.account_addresses.extend(new_addresses.to_vec());

        let edit_request: EditWebhookRequest = EditWebhookRequest {
            webhook_id: webhook_id.to_string(),
            webhook_url: webhook.webhook_url,
            transaction_types: webhook.transaction_types,
            auth_header: None,
            txn_status: webhook.txn_status,
            encoding: webhook.encoding,
            account_addresses: webhook.account_addresses,
            webhook_type: webhook.webhook_type,
        };
        self.edit_webhook(edit_request).await
    }

    /// Removes a list of addresses from an existing webhook by its ID
    ///
    /// # Arguments
    /// * `webhook_id` - The ID of the webhook to edit
    /// * `addresses_to_remove` - The vector of addresses to be removed from the webhook provided
    ///
    /// # Returns
    /// A `Result` wrapping the edited `Webhook`, if successful
    pub async fn remove_addresses_from_webhook(
        &self,
        webhook_id: &str,
        addresses_to_remove: &[String],
    ) -> Result<Webhook> {
        let mut webhook: Webhook = self.get_webhook_by_id(webhook_id).await?;
        webhook
            .account_addresses
            .retain(|address| !addresses_to_remove.contains(address));

        let edit_request: EditWebhookRequest = EditWebhookRequest {
            webhook_id: webhook_id.to_string(),
            webhook_url: webhook.webhook_url,
            transaction_types: webhook.transaction_types,
            auth_header: None,
            txn_status: webhook.txn_status,
            encoding: webhook.encoding,
            account_addresses: webhook.account_addresses,
            webhook_type: webhook.webhook_type,
        };

        self.edit_webhook(edit_request).await
    }

    /// Gets a webhook config given a webhook ID
    ///
    /// # Arguments
    /// * `webhook_id` - The ID of the webhook to be updated
    ///
    /// # Returns
    /// A `Result` wrapping the `Webhook` queried, if it exists
    pub async fn get_webhook_by_id(&self, webhook_id: &str) -> Result<Webhook> {
        let webhook_id = validate_path_id(webhook_id, "webhook_id")?;
        let api_key = self.config.require_api_key("webhook operations")?;
        let url: String = format!(
            "{}v0/webhooks/{}?api-key={}",
            self.config.endpoints.api,
            webhook_id,
            api_key.as_str()
        );
        let parsed_url: Url = Url::parse(&url)?;

        self.rpc_client.handler.send(Method::GET, parsed_url, None::<&()>).await
    }

    /// Retrieves all Helius webhooks programmatically
    ///
    /// The API leaves addresses out of the list, so `account_addresses` is always empty. Use `get_webhook_by_id` to read
    /// a webhook's addresses
    ///
    /// # Returns
    /// A `Result` containing a vector of `Webhook` representing all configured webhooks for a given account
    pub async fn get_all_webhooks(&self) -> Result<Vec<Webhook>> {
        let api_key = self.config.require_api_key("webhook operations")?;
        let url: String = format!("{}v0/webhooks?api-key={}", self.config.endpoints.api, api_key.as_str());
        let parsed_url: Url = Url::parse(&url)?;

        let mut webhooks: Vec<Value> = self
            .rpc_client
            .handler
            .send(Method::GET, parsed_url, None::<&()>)
            .await?;

        // Only the list may leave the addresses out. `Webhook` itself requires them, so that appending or removing
        // addresses fails on an incomplete webhook instead of overwriting its saved addresses
        for webhook in webhooks.iter_mut().filter_map(Value::as_object_mut) {
            webhook.entry("accountAddresses").or_insert_with(|| json!([]));
        }

        Ok(serde_json::from_value(Value::Array(webhooks))?)
    }

    /// Toggles a webhook on or off without deleting it
    ///
    /// Use this to re-enable a webhook that was automatically disabled due to a high endpoint
    /// failure rate, or to temporarily pause deliveries. After re-enabling, the webhook enters
    /// a 24-hour grace period during which it will not be automatically disabled again.
    ///
    /// # Arguments
    /// * `request` - A `ToggleWebhookRequest` containing the webhook ID and the desired `active` state
    ///
    /// # Returns
    /// A `Result` wrapping the updated `Webhook`, or a `HeliusError` if the request fails
    pub async fn toggle_webhook(&self, request: ToggleWebhookRequest) -> Result<Webhook> {
        let webhook_id = validate_path_id(&request.webhook_id, "webhook_id")?;
        let api_key = self.config.require_api_key("webhook operations")?;
        let url: String = format!(
            "{}v0/webhooks/{}?api-key={}",
            self.config.endpoints.api,
            webhook_id,
            api_key.as_str()
        );
        let parsed_url: Url = Url::parse(&url)?;

        self.rpc_client
            .handler
            .send(Method::PATCH, parsed_url, Some(&request))
            .await
    }

    /// Deletes a given Helius webhook programmatically
    ///
    /// # Arguments
    /// * `webhook_id` - The ID of the webhook to be deleted
    ///
    /// # Returns
    /// A unit since there isn't any response
    pub async fn delete_webhook(&self, webhook_id: &str) -> Result<()> {
        let webhook_id = validate_path_id(webhook_id, "webhook_id")?;
        let api_key = self.config.require_api_key("webhook operations")?;
        let url: String = format!(
            "{}v0/webhooks/{}?api-key={}",
            self.config.endpoints.api,
            webhook_id,
            api_key.as_str()
        );
        let parsed_url: Url = Url::parse(&url)?;

        self.rpc_client
            .handler
            .send(Method::DELETE, parsed_url, None::<&()>)
            .await
    }
}
