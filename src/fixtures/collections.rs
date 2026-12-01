/// A collection of a demo user with the demo assets in it. seed adds the assets through
/// POST /api/collections/:id/assets (409 = already there).
pub struct DemoCollection {
    pub owner: &'static str,
    /// 1 to 100 characters; seed skips a collection whose name the owner has already.
    pub name: &'static str,
    /// At most 2000 characters.
    pub description: &'static str,
    /// (owner, asset name) of demo assets, in the order they are added; at most 1000, each once.
    pub assets: &'static [(&'static str, &'static str)],
}

const fn c(
    owner: &'static str,
    name: &'static str,
    description: &'static str,
    assets: &'static [(&'static str, &'static str)],
) -> DemoCollection {
    DemoCollection {
        owner,
        name,
        description,
        assets,
    }
}

pub const COLLECTIONS: &[DemoCollection] = &[
    c(
        "curious_eva",
        "Dungeon crawler",
        "Tiles, enemies and props for a small top-down dungeon game.",
        &[
            ("pixel_forge", "Dungeon tileset 16x16"),
            ("pixel_forge", "Knight sprite sheet"),
            ("pixel_forge", "Slime enemy pack"),
            ("lowpoly_lena", "Modular dungeon kit"),
            ("foley_filip", "Footstep on stone"),
        ],
    ),
    c(
        "curious_eva",
        "Retro sound pack",
        "Chiptune jingles and blips for menus, pickups and level ups.",
        &[
            ("synthwave_sam", "Menu confirm"),
            ("synthwave_sam", "Level up jingle"),
            ("synthwave_sam", "Pickup blip"),
            ("synthwave_sam", "Power down"),
        ],
    ),
    c(
        "curious_eva",
        "Maybe later",
        "Things that look interesting but do not fit the current project.",
        &[
            ("voxel_vera", "Voxel bridge"),
            ("skybox_karel", "Fog panorama"),
        ],
    ),
    c(
        "jan_plays",
        "Game jam kit",
        "Everything needed to get a 48-hour jam game running fast.",
        &[
            ("pixel_forge", "Pixel UI kit"),
            ("pixel_forge", "Coin and gem pickups"),
            ("pixel_forge", "Pixel font sheet"),
            ("synthwave_sam", "Pickup blip"),
            ("tomas_tiles", "Arena"),
        ],
    ),
    c(
        "jan_plays",
        "Sci-fi shooter",
        "Lasers, robots and alien skies.",
        &[
            ("pixel_forge", "Robot enemies"),
            ("synthwave_sam", "Laser shot"),
            ("skybox_karel", "Alien world skybox"),
            ("foley_filip", "Alarm"),
        ],
    ),
    c(
        "mapmaker_mira",
        "Map inspiration",
        "Maps by other people whose layout I like.",
        &[
            ("tomas_tiles", "River valley"),
            ("tomas_tiles", "Castle courtyard"),
            ("tomas_tiles", "Maze level"),
        ],
    ),
    c(
        "mapmaker_mira",
        "Town building",
        "Houses, market stalls and harbour pieces for a cosy town map.",
        &[
            ("pixel_forge", "Village houses"),
            ("lowpoly_lena", "Market table"),
            ("voxel_vera", "Voxel cottage"),
            ("foley_filip", "Bell chime"),
        ],
    ),
    c(
        "lowpoly_lena",
        "Skyboxes for renders",
        "Skies and ground planes that make low poly models look good in screenshots.",
        &[
            ("skybox_karel", "Sunset skybox"),
            ("skybox_karel", "Night sky skybox"),
            ("skybox_karel", "Overcast skybox"),
            ("skybox_karel", "Grass ground plane"),
        ],
    ),
    c("lowpoly_lena", "Reference", "", &[]),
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
    fn assets_are_demo_assets_once_each() {
        use crate::fixtures::assets::ASSETS;
        for collection in COLLECTIONS {
            assert!(collection.assets.len() <= 1000, "{}", collection.name);
            let unique: HashSet<_> = collection.assets.iter().collect();
            assert_eq!(unique.len(), collection.assets.len(), "{}", collection.name);
            for (owner, name) in collection.assets {
                assert!(
                    ASSETS
                        .iter()
                        .any(|asset| asset.owner == *owner && asset.name == *name),
                    "{} → {owner} / {name}",
                    collection.name
                );
            }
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
