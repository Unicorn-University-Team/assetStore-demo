//! wipe: deletes the demo assets through the API (the catalog removes the files from S3 too), then writes SQL that
//! deletes the demo reports, reviews, collections and accounts. Touches nothing outside the demo e-mail domain.

use anyhow::Result;

use crate::config::Config;
use crate::fixtures::users::DEMO_EMAIL_DOMAIN;
use crate::sql::{SqlFile, quote, uuid};
use crate::summary::Summary;
use crate::users::log_in_all;

pub async fn run(config: &Config, dry_run: bool, sql: &mut SqlFile) -> Result<Summary> {
    crate::status::check_services(config).await?;
    let accounts = log_in_all(config, false, dry_run).await?;
    let mut summary = Summary::new("wipe", dry_run);

    let mut deleted = 0;
    let mut collections = 0;
    let mut ids = Vec::new();
    for account in &accounts {
        let Some(owner) = &account.account else {
            continue;
        };
        ids.push(uuid(&owner.id)?);
        // Only counted here; SQL below deletes them (the API cannot delete a collection).
        collections += account.session.collections().await?.len();
        for asset in account.session.assets_of(&owner.id).await? {
            if !dry_run {
                account.session.delete_asset(&asset.id).await?;
                println!("deleted {} / {}", account.user.username, asset.name);
            }
            deleted += 1;
        }
    }
    summary.count("🗑️", "Smazané assety", deleted);
    summary.count("📚", "Demo kolekce ke smazání", collections);
    summary.count(
        "👤",
        "Demo účty ke smazání",
        accounts
            .iter()
            .filter(|account| account.account.is_some() || account.suspended)
            .count(),
    );

    if !ids.is_empty() {
        let list = ids.join(", ");
        sql.add(
            "community",
            format!("DELETE FROM report WHERE author_id IN ({list}) OR asset_owner_id IN ({list})"),
        );
        // Reviews of the demo assets went with the assets: catalog calls community DELETE /internal/assets/:assetId
        // (AssetContentModel.deleteByAsset), which removes their reviews and collection links. What is left are the
        // reviews demo users wrote on other assets, and the collections of demo users (also ones made by hand on
        // presentations); their collection_asset rows go with them (ON DELETE CASCADE).
        sql.add(
            "community",
            format!("DELETE FROM review WHERE author_id IN ({list})"),
        );
        sql.add(
            "community",
            format!("DELETE FROM collection WHERE owner_id IN ({list})"),
        );
    }
    // Sessions go with the accounts (ON DELETE CASCADE).
    sql.add(
        "identity",
        format!(
            "DELETE FROM user_account WHERE email LIKE {}",
            quote(&format!("%@{DEMO_EMAIL_DOMAIN}"))
        ),
    );
    if accounts.iter().any(|account| account.suspended) {
        summary.notes.push(
            "Zablokovaný demo účet se nedá přihlásit: jeho reporty, recenze a kolekce (pokud nějaké má) SQL nesmaže."
                .into(),
        );
    }
    Ok(summary)
}
