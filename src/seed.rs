//! seed: demo users, assets with real files, reports, reviews and collections, through the public API. What the API cannot do goes to
//! the SQL file (sql.rs).

use std::collections::HashMap;

use anyhow::{Context, Result};

use crate::config::Config;
use crate::fixtures::assets::ASSETS;
use crate::fixtures::collections::COLLECTIONS;
use crate::fixtures::reports::REPORTS;
use crate::fixtures::reviews::REVIEWS;
use crate::fixtures::users::Kind;
use crate::sql::{SqlFile, quote, uuid};
use crate::summary::Summary;
use crate::users::log_in_all;

pub async fn run(config: &Config, dry_run: bool, sql: &mut SqlFile) -> Result<Summary> {
    crate::status::check_services(config).await?;
    let accounts = log_in_all(config, true, dry_run).await?;
    let mut summary = Summary::new("seed", dry_run);
    summary.show_logins = true;

    // Roles and blocked accounts: only SQL can set them. By e-mail, so it works before the first login too.
    for account in &accounts {
        let email = quote(&account.user.email());
        match account.user.kind {
            Kind::Admin => sql.add(
                "identity",
                format!("UPDATE user_account SET role = 'ADMIN' WHERE email = {email}"),
            ),
            Kind::Suspended => sql.add(
                "identity",
                format!("UPDATE user_account SET status = 'SUSPENDED' WHERE email = {email}"),
            ),
            _ => {}
        }
    }
    let created_users = accounts.iter().filter(|account| account.created).count();
    summary.count("👤", "Nově vytvoření uživatelé", created_users);
    let existing = accounts
        .iter()
        .filter(|account| account.account.is_some() || account.suspended)
        .count();
    summary.count(
        "👥",
        "Uživatelé, kteří už existovali",
        existing - created_users,
    );

    // Tags: every tag of the fixtures must exist before an asset can carry it (AM tag/create). Tags are shared by
    // everybody, so an existing one is just used and wipe leaves them.
    let mut tag_names: Vec<&str> = ASSETS
        .iter()
        .flat_map(|asset| asset.tags.iter().copied())
        .collect();
    tag_names.sort_unstable();
    tag_names.dedup();
    let mut new_tags = 0;
    if let Some(account) = accounts.iter().find(|account| account.account.is_some()) {
        for tag in &tag_names {
            if dry_run {
                continue;
            }
            if account.session.create_tag(tag).await? {
                println!("created tag {tag}");
                new_tags += 1;
            }
        }
    }
    summary.count("🏷️", "Nové tagy", new_tags);

    // Assets: skip the ones the owner already has (same name), upload the rest.
    let mut updated = 0;
    let mut asset_ids: HashMap<(&str, &str), String> = HashMap::new();
    let mut new_assets = Vec::new();
    for account in &accounts {
        let Some(owner) = &account.account else {
            continue;
        };
        let existing = account.session.assets_of(&owner.id).await?;
        for asset in ASSETS
            .iter()
            .filter(|asset| asset.owner == account.user.username)
        {
            if let Some(found) = existing.iter().find(|item| item.name == asset.name) {
                asset_ids.insert((asset.owner, asset.name), found.id.clone());
                // Assets seeded before tags and previews existed get them now; an up-to-date asset is left alone.
                let mut wanted: Vec<&str> = asset.tags.to_vec();
                wanted.sort_unstable();
                let tags = found.tag_list != wanted;
                let preview = found.preview_url.is_none();
                if tags || preview {
                    let what = match (tags, preview) {
                        (true, true) => "tags + preview",
                        (true, false) => "tags",
                        _ => "preview",
                    };
                    if dry_run {
                        println!("would update {} / {} ({what})", asset.owner, asset.name);
                    } else {
                        account
                            .session
                            .update_existing(found, asset, tags, preview)
                            .await?;
                        println!("updated {} / {} ({what})", asset.owner, asset.name);
                    }
                    updated += 1;
                }
                continue;
            }
            if dry_run {
                println!("would upload {} / {}", asset.owner, asset.name);
                new_assets.push((asset.owner, asset.name));
                continue;
            }
            let uploaded = account.session.upload(asset).await?;
            println!("uploaded {} / {}", asset.owner, asset.name);
            asset_ids.insert((asset.owner, asset.name), uploaded.id);
            new_assets.push((asset.owner, asset.name));
        }
    }
    summary.count("📦", "Nahrané assety", new_assets.len());
    summary.count(
        "🔧",
        "Existující assety s doplněnými tagy nebo náhledem",
        updated,
    );
    let uploaded = if dry_run { 0 } else { new_assets.len() };
    summary.count(
        "🗃️",
        "Assety, které už existovaly",
        asset_ids.len() - uploaded,
    );

    // Publication dates spread over the last weeks and download counts (never lower than the real ones).
    for asset in ASSETS {
        let Some(id) = asset_ids.get(&(asset.owner, asset.name)) else {
            continue;
        };
        sql.add(
            "catalog",
            format!(
                "UPDATE asset SET created_at = now() - interval '{} days', updated_at = now() - interval '{} days', \
                 download_count = GREATEST(download_count, {}) WHERE id = {}",
                asset.days_ago,
                asset.days_ago,
                asset.downloads,
                uuid(id)?
            ),
        );
    }

    // Reports only on assets uploaded in this run, so running seed again never reports twice.
    let admin = accounts
        .iter()
        .find(|account| account.user.kind == Kind::Admin)
        .and_then(|account| account.account.clone());
    let mut reports = 0;
    for report in REPORTS {
        if !new_assets.contains(&(report.asset_owner, report.asset_name)) {
            continue;
        }
        reports += 1;
        if dry_run {
            continue;
        }
        let author = accounts
            .iter()
            .find(|account| account.user.username == report.author)
            .context("report author")?;
        let asset_id = asset_ids
            .get(&(report.asset_owner, report.asset_name))
            .context("reported asset")?;
        let created = author.session.report(asset_id, report.reason).await?;
        if report.rejected
            && let Some(admin) = &admin
        {
            sql.add(
                "community",
                format!(
                    "UPDATE report SET status = 'rejected', decided_by = {}, decided_at = now() \
                     WHERE id = {} AND status = 'open'",
                    uuid(&admin.id)?,
                    uuid(&created.id)?
                ),
            );
        }
    }
    summary.count("🚩", "Nové reporty", reports);

    // Reviews: unlike reports, sent on every run, so assets that existed already get them too. community keeps one
    // review per user and asset: a review sent again answers 409 and counts as existing.
    let mut new_reviews = 0;
    // dry run: who has reviewed an existing asset already, asked once per asset.
    let mut reviewers: HashMap<String, Vec<String>> = HashMap::new();
    for review in REVIEWS {
        let author = accounts
            .iter()
            .find(|account| account.user.username == review.author)
            .context("review author")?;
        let asset_id = asset_ids.get(&(review.asset_owner, review.asset_name));
        let what = format!(
            "{} → {} / {} ({}★)",
            review.author, review.asset_owner, review.asset_name, review.rating
        );
        if dry_run {
            // New unless both the author and the asset exist and the author has reviewed it.
            let exists = match (asset_id, &author.account) {
                (Some(id), Some(user)) => {
                    if !reviewers.contains_key(id) {
                        let found = author.session.reviewers_of(id).await?;
                        reviewers.insert(id.clone(), found);
                    }
                    reviewers[id].contains(&user.id)
                }
                _ => false,
            };
            if !exists {
                println!("would review {what}");
                new_reviews += 1;
            }
            continue;
        }
        let asset_id = asset_id.context("reviewed asset")?;
        if author
            .session
            .review(asset_id, review.rating, review.comment)
            .await?
        {
            println!("reviewed {what}");
            new_reviews += 1;
        }
    }
    summary.count("⭐", "Nové recenze", new_reviews);

    // Collections: one the owner has already (same name) is reused. Their assets are sent on every run, like reviews:
    // an asset that is in the collection already answers 409.
    let mut new_collections = 0;
    let mut new_links = 0;
    for account in &accounts {
        let wanted: Vec<_> = COLLECTIONS
            .iter()
            .filter(|collection| collection.owner == account.user.username)
            .collect();
        if wanted.is_empty() {
            continue;
        }
        let existing = match &account.account {
            Some(_) => account.session.collections().await?,
            None => Vec::new(),
        };
        for collection in wanted {
            let what = format!("{} / {}", collection.owner, collection.name);
            let found = existing.iter().find(|item| item.name == collection.name);
            if dry_run {
                let present = match found {
                    Some(item) => account.session.collection_assets(&item.id).await?,
                    None => {
                        println!("would create collection {what}");
                        new_collections += 1;
                        Vec::new()
                    }
                };
                for (owner, name) in collection.assets {
                    let in_it = asset_ids
                        .get(&(*owner, *name))
                        .is_some_and(|id| present.contains(id));
                    if !in_it {
                        println!("would add {owner} / {name} → {what}");
                        new_links += 1;
                    }
                }
                continue;
            }
            let collection_id = match found {
                Some(item) => item.id.clone(),
                None => {
                    let created = account
                        .session
                        .create_collection(collection.name, collection.description)
                        .await?;
                    println!("created collection {what}");
                    new_collections += 1;
                    created.id
                }
            };
            for (owner, name) in collection.assets {
                let asset_id = asset_ids
                    .get(&(*owner, *name))
                    .with_context(|| format!("asset {owner} / {name} for collection {what}"))?;
                if account
                    .session
                    .add_to_collection(&collection_id, asset_id)
                    .await?
                {
                    println!("added {owner} / {name} → {what}");
                    new_links += 1;
                }
            }
        }
    }
    summary.count("📚", "Nové kolekce", new_collections);
    summary.count("🧷", "Nové assety v kolekcích", new_links);
    let ids = asset_ids
        .iter()
        .map(|((owner, name), id)| ((owner.to_string(), name.to_string()), id.clone()))
        .collect();
    crate::status::showcase_links(config, &ids, &mut summary);
    Ok(summary)
}
