/// A review by a demo user on a demo asset of somebody else. community allows one review per user and asset, so
/// sending it again answers 409 and seed treats that as "exists already".
pub struct DemoReview {
    pub author: &'static str,
    pub asset_owner: &'static str,
    pub asset_name: &'static str,
    /// Whole stars, 1 to 5.
    pub rating: u8,
    /// Optional, at most 2000 characters.
    pub comment: Option<&'static str>,
}

const fn r(
    author: &'static str,
    asset_owner: &'static str,
    asset_name: &'static str,
    rating: u8,
    comment: Option<&'static str>,
) -> DemoReview {
    DemoReview {
        author,
        asset_owner,
        asset_name,
        rating,
        comment,
    }
}

pub const REVIEWS: &[DemoReview] = &[
    // The showcase assets get several reviews each, so their pages look alive.
    r(
        "curious_eva",
        "lowpoly_lena",
        "Low poly crate",
        5,
        Some(
            "Exactly what I needed for my first Godot prototype. Clean topology and it reads well from far away.",
        ),
    ),
    r(
        "voxel_vera",
        "lowpoly_lena",
        "Low poly crate",
        4,
        Some("Nice and light. A second texture variant (dark wood) would make it perfect."),
    ),
    r(
        "jan_plays",
        "lowpoly_lena",
        "Low poly crate",
        2,
        Some(
            "The preview spins fine, but the model came in huge in Blender. Had to scale it down by 100.",
        ),
    ),
    r("skybox_karel", "lowpoly_lena", "Low poly crate", 5, None),
    r(
        "demo_admin",
        "lowpoly_lena",
        "Low poly crate",
        4,
        Some("Good example of a tidy 3D upload: small file, clear name, useful tags."),
    ),
    r(
        "curious_eva",
        "synthwave_sam",
        "Level up jingle",
        5,
        Some("Short, happy and not annoying even after the twentieth level up. Love it."),
    ),
    r(
        "foley_filip",
        "synthwave_sam",
        "Level up jingle",
        4,
        Some("Well mixed. The tail is a bit long for fast-paced games, but easy to trim."),
    ),
    r("pixel_forge", "synthwave_sam", "Level up jingle", 5, None),
    r(
        "jan_plays",
        "synthwave_sam",
        "Level up jingle",
        3,
        Some("Fine, but it sounds a lot like every other retro jingle out there."),
    ),
    r(
        "mapmaker_mira",
        "synthwave_sam",
        "Level up jingle",
        4,
        Some("Using it in a jam game this weekend. Thanks for sharing!"),
    ),
    r(
        "jan_plays",
        "pixel_forge",
        "Knight sprite sheet",
        5,
        Some(
            "The walk cycle is super smooth for only six frames. The attack animation has real weight.",
        ),
    ),
    r(
        "curious_eva",
        "pixel_forge",
        "Knight sprite sheet",
        4,
        Some("Great sprite. I wish there was a separate frame for taking damage."),
    ),
    r(
        "tomas_tiles",
        "pixel_forge",
        "Knight sprite sheet",
        5,
        Some("Fits my 16x16 tilesets perfectly, same palette feel."),
    ),
    r(
        "lowpoly_lena",
        "pixel_forge",
        "Knight sprite sheet",
        4,
        None,
    ),
    r(
        "demo_admin",
        "pixel_forge",
        "Knight sprite sheet",
        5,
        Some("One of the most downloaded assets on the site, and it shows why."),
    ),
    r(
        "mapmaker_mira",
        "tomas_tiles",
        "River valley",
        5,
        Some(
            "Opens in Tiled without any missing tilesets. The layers are named sensibly, which is rare.",
        ),
    ),
    r(
        "curious_eva",
        "tomas_tiles",
        "River valley",
        3,
        Some(
            "Nice layout, but I could not see a preview on the site, so I had to download it first.",
        ),
    ),
    r("jan_plays", "tomas_tiles", "River valley", 4, None),
    r(
        "pixel_forge",
        "tomas_tiles",
        "River valley",
        4,
        Some("Good base map. I swapped in my forest tileset and it worked straight away."),
    ),
    // A few reviews spread over the rest of the catalogue.
    r(
        "curious_eva",
        "pixel_forge",
        "Slime enemy pack",
        5,
        Some("The squish animation is adorable."),
    ),
    r("jan_plays", "pixel_forge", "Pixel UI kit", 3, None),
    r(
        "synthwave_sam",
        "pixel_forge",
        "Dungeon tileset 16x16",
        4,
        Some("Solid tileset. The corner pieces took me a while to figure out."),
    ),
    r(
        "jan_plays",
        "pixel_forge",
        "Weapon icons",
        1,
        Some("Half of these look traced from a commercial game. Reported it."),
    ),
    r(
        "curious_eva",
        "lowpoly_lena",
        "Modular dungeon kit",
        5,
        Some("Snaps to the grid exactly as described. Built a whole level in an afternoon."),
    ),
    r(
        "tomas_tiles",
        "lowpoly_lena",
        "Stone pillar",
        3,
        Some("Decent, but the normals on the top face look flipped in Unity."),
    ),
    r("jan_plays", "voxel_vera", "Voxel tree", 4, None),
    r(
        "lowpoly_lena",
        "voxel_vera",
        "Voxel cottage",
        5,
        Some("Charming. The chimney detail is a nice touch."),
    ),
    r(
        "curious_eva",
        "mapmaker_mira",
        "Harbour town",
        4,
        Some("Lots of small streets to explore. Would love a night version."),
    ),
    r(
        "jan_plays",
        "mapmaker_mira",
        "Island map",
        2,
        Some("The map is mostly water. Not much to do with it."),
    ),
    r("foley_filip", "tomas_tiles", "Castle courtyard", 4, None),
    r(
        "jan_plays",
        "synthwave_sam",
        "Laser shot",
        2,
        Some("Clips at the start, you can hear a pop on every shot."),
    ),
    r(
        "curious_eva",
        "synthwave_sam",
        "Menu confirm",
        5,
        Some("Satisfying click. Using it for every button now."),
    ),
    r(
        "synthwave_sam",
        "foley_filip",
        "Footstep on stone",
        5,
        Some("Properly recorded foley, no background hiss at all."),
    ),
    r("curious_eva", "foley_filip", "Door knock", 4, None),
    r(
        "jan_plays",
        "skybox_karel",
        "Sunset skybox",
        5,
        Some("The colours are gorgeous and there is no visible seam between the faces."),
    ),
    r(
        "voxel_vera",
        "skybox_karel",
        "Night sky skybox",
        4,
        Some("Works well with my voxel scenes. A moon would be nice."),
    ),
    r("curious_eva", "skybox_karel", "Fog panorama", 1, None),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::assets::{ASSETS, SHOWCASE};
    use crate::fixtures::users::{Kind, USERS};
    use std::collections::HashSet;

    #[test]
    fn reviews_point_at_demo_assets_of_somebody_else() {
        for review in REVIEWS {
            let name = review.asset_name;
            assert!(
                ASSETS
                    .iter()
                    .any(|asset| asset.owner == review.asset_owner && asset.name == name),
                "{name}"
            );
            // community: 403 for a review of one's own asset; a suspended account cannot log in.
            assert_ne!(review.author, review.asset_owner, "{name}");
            assert!(
                USERS
                    .iter()
                    .any(|user| user.username == review.author && user.kind != Kind::Suspended),
                "{}",
                review.author
            );
        }
    }

    #[test]
    fn one_review_per_author_and_asset() {
        let pairs: HashSet<_> = REVIEWS
            .iter()
            .map(|review| (review.author, review.asset_owner, review.asset_name))
            .collect();
        assert_eq!(pairs.len(), REVIEWS.len());
    }

    #[test]
    fn ratings_and_comments_pass_community_rules() {
        for review in REVIEWS {
            assert!((1..=5).contains(&review.rating), "{}", review.asset_name);
            if let Some(comment) = review.comment {
                let length = comment.trim().chars().count();
                assert!(length > 0 && length <= 2000, "{}", review.asset_name);
            }
        }
        assert!(REVIEWS.iter().any(|review| review.comment.is_none()));
        for stars in 1..=5 {
            assert!(
                REVIEWS.iter().any(|review| review.rating == stars),
                "{stars}"
            );
        }
    }

    #[test]
    fn showcase_assets_have_several_reviews() {
        for (_, owner, name, _) in SHOWCASE {
            let count = REVIEWS
                .iter()
                .filter(|review| review.asset_owner == *owner && review.asset_name == *name)
                .count();
            assert!(count >= 3, "{name}: {count}");
        }
    }
}
