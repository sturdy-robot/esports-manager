// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use domain::{PlayerId, TeamId};

use crate::{BrokenSave, GenreContent, Save, World};

/// A picture of a person, as it is in its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// How to read the bytes.
    pub format: ImageFormat,
    /// The whole file.
    pub bytes: Vec<u8>,
}

/// The kinds of picture that a browser and a package share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    /// Shapes.
    Svg,
    /// Pixels, without loss.
    Png,
    /// Pixels, made for photos.
    Jpeg,
    /// Pixels, usually the smallest file.
    WebP,
}

impl ImageFormat {
    /// Every format.
    pub const ALL: [Self; 4] = [Self::Svg, Self::Png, Self::Jpeg, Self::WebP];

    const fn media_type(self) -> &'static str {
        match self {
            Self::Svg => "image/svg+xml",
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::WebP => "image/webp",
        }
    }
}

impl Image {
    /// An address that has the whole picture in it. As an image, a mod's
    /// picture can't run scripts or load anything.
    pub(crate) fn address(&self) -> String {
        let bytes = STANDARD.encode(&self.bytes);
        format!("{}{bytes}", start_of_address(self.format))
    }

    /// Reads an address back, or returns nothing if it has another format.
    pub(crate) fn from_address(address: &str, format: ImageFormat) -> Option<Self> {
        let bytes = address.strip_prefix(&start_of_address(format))?;
        let bytes = STANDARD.decode(bytes).ok()?;
        Some(Self { format, bytes })
    }
}

fn start_of_address(format: ImageFormat) -> String {
    format!("data:{};base64,", format.media_type())
}

/// The address of each player's picture, by the player's id. A player without a
/// picture isn't there.
pub type Pictures = BTreeMap<String, String>;

/// The pictures of the user's own players.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn squad_pictures(save: &mut impl Save) -> Result<Pictures, BrokenSave> {
    let team = save.now()?.team;
    Ok(addresses(&save.pictures_of(&team)?))
}

/// The pictures of a team that a new coach is looking at.
#[must_use]
pub fn offered_pictures(world: &World, team: &str) -> Pictures {
    let GenreContent::Moba(content) = &world.genre;
    let plays_there = |id: &PlayerId| {
        let player = content.players.get(id);
        let theirs = player.and_then(|player| player.team.as_ref());
        theirs.map(TeamId::to_string).as_deref() == Some(team)
    };
    let theirs = world.pictures.iter().filter(|(id, _)| plays_there(id));
    addresses(theirs)
}

pub(crate) fn addresses<'a>(
    images: impl IntoIterator<Item = (&'a PlayerId, &'a Image)>,
) -> Pictures {
    images
        .into_iter()
        .map(|(id, image)| (id.to_string(), image.address()))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Image, ImageFormat, Pictures, addresses, offered_pictures, squad_pictures};
    use crate::save::fake::{Broken, OneTeam, broken};
    use crate::test_world::world;

    fn image(format: ImageFormat) -> Image {
        Image {
            format,
            bytes: b"hi".to_vec(),
        }
    }

    #[test]
    fn an_address_has_the_format_and_the_whole_picture() {
        let id = "player:a".parse().unwrap();
        let shown = ImageFormat::ALL.map(|format| addresses([(&id, &image(format))]));
        let expected = ["svg+xml", "png", "jpeg", "webp"]
            .map(|format| format!("data:image/{format};base64,aGk="))
            .map(|address| Pictures::from([("player:a".to_owned(), address)]));
        assert_eq!(shown, expected);
    }

    #[test]
    fn a_squad_has_the_pictures_of_its_save() {
        let content = moba::Content {
            roles: BTreeMap::new(),
            players: BTreeMap::new(),
        };
        let mut save = OneTeam::us(None, content);
        assert_eq!(squad_pictures(&mut save), Ok(Pictures::new()));
        let id = "player:a".parse().unwrap();
        save.pictures.insert(id, image(ImageFormat::Png));
        let shown = squad_pictures(&mut save).unwrap();
        assert_eq!(shown.into_keys().collect::<Vec<_>>(), ["player:a"]);
        assert_eq!(squad_pictures(&mut Broken), Err(broken()));
    }

    #[test]
    fn a_team_on_offer_only_has_its_own_pictures() {
        let mut world = world();
        let crate::GenreContent::Moba(content) = &world.genre;
        let everyone: Vec<_> = content.players.keys().cloned().collect();
        world.pictures = everyone
            .iter()
            .map(|id| (id.clone(), image(ImageFormat::WebP)))
            .collect();
        let strong = world
            .teams
            .iter()
            .find(|(_, team)| &*team.name.to_string() == "Strong");
        let team = strong.unwrap().0.clone();
        let theirs = content
            .players
            .iter()
            .filter(|(_, one)| one.team.as_ref() == Some(&team));
        let expected: Vec<String> = theirs.map(|(id, _)| id.to_string()).collect();
        assert!(!expected.is_empty() && expected.len() < everyone.len());
        let shown = offered_pictures(&world, &team.to_string());
        assert_eq!(shown.into_keys().collect::<Vec<_>>(), expected);
        assert_eq!(offered_pictures(&world, "team:nobody"), Pictures::new());
    }
}
