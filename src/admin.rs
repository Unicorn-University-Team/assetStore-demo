//! admin: ban, unban and delete chosen users or assets, one or many. Works as demo_admin. Users and assets are
//! deleted through the public API (files and linked content go with them). The API has no ban, so ban and unban are
//! SQL (--sql-out). Admin accounts are never touched.

use anyhow::{Context, Result, bail};
use clap::Subcommand;

use crate::api::{Account, Login, Session};
use crate::config::Config;
use crate::fixtures::users::{Kind, USERS};
use crate::sql::{SqlFile, uuid};

#[derive(Subcommand)]
pub enum AdminCommand {
    /// List all accounts (no e-mails: the Actions log is public).
    Users,
    /// Block accounts; they cannot log in any more.
    Ban {
        #[arg(required = true)]
        usernames: Vec<String>,
    },
    /// Unblock accounts.
    Unban {
        #[arg(required = true)]
        usernames: Vec<String>,
    },
    /// Delete banned accounts with everything they own. Cannot be undone.
    DeleteUsers {
        #[arg(required = true)]
        usernames: Vec<String>,
    },
    /// Delete assets by id, or every asset of the given owners. Cannot be undone.
    DeleteAssets {
        ids: Vec<String>,
        #[arg(long)]
        owner: Vec<String>,
    },
}

impl AdminCommand {
    pub fn changes_data(&self) -> bool {
        !matches!(self, Self::Users)
    }
}

pub async fn run(
    config: &Config,
    command: &AdminCommand,
    dry_run: bool,
    sql: &mut SqlFile,
) -> Result<()> {
    let session = Session::new(config)?;
    let admin = USERS
        .iter()
        .find(|user| user.kind == Kind::Admin)
        .context("no demo admin")?;
    if !matches!(session.login(&admin.email()).await?, Login::Ok(_)) {
        bail!(
            "cannot log in as {}: run seed first and check DEMO_PASSWORD",
            admin.username
        );
    }
    let accounts = session.accounts().await?;
    let mode = if dry_run { "would " } else { "" };

    match command {
        AdminCommand::Users => {
            for user in &accounts {
                println!(
                    "{:<24} {:<6} {:<10} violations: {}",
                    user.username, user.role, user.status, user.confirmed_violations
                );
            }
            println!("{} accounts", accounts.len());
        }
        AdminCommand::Ban { usernames } | AdminCommand::Unban { usernames } => {
            let ban = matches!(command, AdminCommand::Ban { .. });
            // Everything is checked before anything is written.
            let mut ids = Vec::new();
            for user in select(&accounts, usernames)? {
                ids.push(uuid(&user.id)?);
                println!(
                    "{mode}{} {}",
                    if ban { "ban" } else { "unban" },
                    user.username
                );
            }
            if !dry_run {
                let ids = ids.join(", ");
                if ban {
                    // Five violations: the site's own rule for an account that may be deleted (US-8).
                    sql.add("identity", format!("UPDATE user_account SET status = 'SUSPENDED', confirmed_violations = GREATEST(confirmed_violations, 5), suspended_at = now() WHERE id IN ({ids}) AND role <> 'ADMIN'"));
                    sql.add(
                        "identity",
                        format!("DELETE FROM session WHERE user_id IN ({ids})"),
                    );
                } else {
                    sql.add("identity", format!("UPDATE user_account SET status = 'ACTIVE', confirmed_violations = (SELECT count(*) FROM user_violation v WHERE v.user_id = user_account.id), suspended_at = NULL WHERE id IN ({ids}) AND role <> 'ADMIN'"));
                }
            }
        }
        AdminCommand::DeleteUsers { usernames } => {
            let selected = select(&accounts, usernames)?;
            if let Some(user) = selected
                .iter()
                .find(|u| !u.status.eq_ignore_ascii_case("suspended"))
            {
                bail!("{} is not banned: ban it first", user.username);
            }
            for user in selected {
                if !dry_run {
                    session.delete_user(&user.id).await?;
                }
                println!("{mode}delete user {}", user.username);
            }
        }
        AdminCommand::DeleteAssets { ids, owner } => {
            if ids.is_empty() && owner.is_empty() {
                bail!("give asset ids or --owner <username>");
            }
            let mut targets = Vec::new();
            for id in ids {
                uuid(id)?;
                targets.push((id.clone(), id.clone()));
            }
            for user in select(&accounts, owner)? {
                for asset in session.assets_of(&user.id).await? {
                    targets.push((asset.id, format!("{} / {}", user.username, asset.name)));
                }
            }
            for (id, label) in &targets {
                if !dry_run {
                    session.delete_asset(id).await?;
                }
                println!("{mode}delete asset {label}");
            }
            println!("{} assets", targets.len());
        }
    }
    Ok(())
}

/// The accounts with these names; fails on an unknown name or an admin.
fn select<'a>(accounts: &'a [Account], usernames: &[String]) -> Result<Vec<&'a Account>> {
    usernames
        .iter()
        .map(|name| {
            let user = accounts
                .iter()
                .find(|user| &user.username == name)
                .with_context(|| format!("no account named {name}"))?;
            if user.role.eq_ignore_ascii_case("admin") {
                bail!("{name} is an admin, admins are never touched");
            }
            Ok(user)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(username: &str, role: &str) -> Account {
        Account {
            id: String::new(),
            username: username.into(),
            role: role.into(),
            status: "ACTIVE".into(),
            confirmed_violations: 0,
        }
    }

    #[test]
    fn refuses_admins_and_unknown_names() {
        let accounts = [account("ann", "USER"), account("boss", "ADMIN")];
        assert_eq!(select(&accounts, &["ann".into()]).unwrap().len(), 1);
        assert!(select(&accounts, &["ann".into(), "boss".into()]).is_err());
        assert!(select(&accounts, &["nobody".into()]).is_err());
    }
}
