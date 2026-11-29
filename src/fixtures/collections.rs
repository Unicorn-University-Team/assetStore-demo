/// A collection of a demo user. community has no endpoint for adding assets to a collection yet, so seed creates
/// them empty; the asset links (collection_asset) are not written through SQL either. Once the API can add assets,
/// a list of assets goes here.
pub struct DemoCollection {
    pub owner: &'static str,
    /// 1 to 100 characters; seed skips a collection whose name the owner has already.
    pub name: &'static str,
    /// At most 2000 characters.
    pub description: &'static str,
}

const fn c(owner: &'static str, name: &'static str, description: &'static str) -> DemoCollection {
    DemoCollection {
        owner,
        name,
        description,
    }
}

pub const COLLECTIONS: &[DemoCollection] = &[
    c(
        "curious_eva",
        "Dungeon crawler",
        "Tiles, enemies and props for a small top-down dungeon game.",
    ),
    c(
        "curious_eva",
        "Retro sound pack",
        "Chiptune jingles and blips for menus, pickups and level ups.",
    ),
    c(
        "curious_eva",
        "Maybe later",
        "Things that look interesting but do not fit the current project.",
    ),
    c(
        "jan_plays",
        "Game jam kit",
        "Everything needed to get a 48-hour jam game running fast.",
    ),
    c(
        "jan_plays",
        "Sci-fi shooter",
        "Lasers, robots and alien skies.",
    ),
    c(
        "mapmaker_mira",
        "Map inspiration",
        "Maps by other people whose layout I like.",
    ),
    c(
        "mapmaker_mira",
        "Town building",
        "Houses, market stalls and harbour pieces for a cosy town map.",
    ),
    c(
        "lowpoly_lena",
        "Skyboxes for renders",
        "Skies and ground planes that make low poly models look good in screenshots.",
    ),
    c("lowpoly_lena", "Reference", ""),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::users::{Kind, USERS};
    use std::collections::HashSet;

    #[test]
    fn collections_pass_community_rules() {
        for collection in COLLECTIONS {
            let name = collection.name;
            assert!(
                USERS
                    .iter()
                    .any(|user| user.username == collection.owner && user.kind != Kind::Suspended),
                "{}",
                collection.owner
            );
            let length = name.trim().chars().count();
            assert!(length > 0 && length <= 100, "{name}");
            assert_eq!(name, name.trim(), "{name}");
            assert!(collection.description.chars().count() <= 2000, "{name}");
        }
    }

    #[test]
    fn names_are_unique_per_owner() {
        let pairs: HashSet<_> = COLLECTIONS
            .iter()
            .map(|collection| (collection.owner, collection.name))
            .collect();
        assert_eq!(pairs.len(), COLLECTIONS.len());
    }
}
