use anyhow::{Context, Result};
use reqwest::StatusCode;

use crate::domain::ids::ShotId;
use crate::domain::shots::{NewShot, Shot, UpdateShot};

use super::BrewlogClient;

pub struct ShotsClient<'a> {
    inner: &'a BrewlogClient,
}

impl<'a> ShotsClient<'a> {
    pub(crate) fn new(inner: &'a BrewlogClient) -> Self {
        Self { inner }
    }

    pub async fn create(&self, payload: &NewShot) -> Result<Shot> {
        let url = self.inner.endpoint("api/v1/shots")?;
        let response = self
            .inner
            .request(reqwest::Method::POST, url)
            .json(payload)
            .send()
            .await
            .context("failed to issue create shot request")?;

        self.inner.handle_response(response).await
    }

    pub async fn list(&self) -> Result<Vec<Shot>> {
        let url = self.inner.endpoint("api/v1/shots")?;
        let response = self
            .inner
            .request(reqwest::Method::GET, url)
            .send()
            .await
            .context("failed to issue list shots request")?;

        self.inner.handle_response(response).await
    }

    pub async fn get(&self, id: ShotId) -> Result<Shot> {
        let url = self.inner.endpoint(&format!("api/v1/shots/{id}"))?;
        let response = self
            .inner
            .request(reqwest::Method::GET, url)
            .send()
            .await
            .context("failed to issue get shot request")?;

        self.inner.handle_response(response).await
    }

    pub async fn update(&self, id: ShotId, payload: &UpdateShot) -> Result<Shot> {
        let url = self.inner.endpoint(&format!("api/v1/shots/{id}"))?;
        let response = self
            .inner
            .request(reqwest::Method::PUT, url)
            .json(payload)
            .send()
            .await
            .context("failed to issue update shot request")?;

        self.inner.handle_response(response).await
    }

    pub async fn delete(&self, id: ShotId) -> Result<()> {
        let url = self.inner.endpoint(&format!("api/v1/shots/{id}"))?;
        let response = self
            .inner
            .request(reqwest::Method::DELETE, url)
            .send()
            .await
            .context("failed to issue delete shot request")?;

        match response.status() {
            StatusCode::NO_CONTENT => Ok(()),
            _ => Err(self.inner.response_error(response).await),
        }
    }
}
