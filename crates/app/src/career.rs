// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Team, TeamId};
use serde::Serialize;
use specta::Type;

use crate::{BrokenSave, Now, Save, Svg};

/// What every page of a career shows around it.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct Career {
    /// The user's team.
    pub team: TeamSummary,
    /// The day it is in the game, such as `2027-02-10`.
    pub today: String,
}

/// What every mention of a team needs.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct TeamSummary {
    /// Its id, such as `team:jacare`.
    pub id: String,
    /// Its full name.
    pub name: String,
    /// Its logo, as the text of an SVG picture. Not every team has one.
    pub logo: Option<String>,
}

impl TeamSummary {
    pub(crate) fn new(id: &TeamId, team: &Team, logo: Option<&Svg>) -> Self {
        Self {
            id: id.to_string(),
            name: team.name.to_string(),
            logo: logo.map(|Svg(text)| text.clone()),
        }
    }
}

/// Shows the user's career.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn career(save: &mut impl Save) -> Result<Career, BrokenSave> {
    let Now { today, team: id } = save.now()?;
    let (team, logo) = save.team(&id)?;
    Ok(Career {
        team: TeamSummary::new(&id, &team, logo.as_ref()),
        today: today.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Career, TeamSummary, career};
    use crate::Svg;
    use crate::save::fake::{Broken, OneTeam, broken};

    #[test]
    fn a_career_has_a_team_and_a_day() {
        let content = moba::Content {
            roles: BTreeMap::new(),
            players: BTreeMap::new(),
        };
        let mut save = OneTeam::us(Some(Svg("<svg/>".to_owned())), content);
        let expected = Career {
            team: TeamSummary {
                id: "team:us".to_owned(),
                name: "Us".to_owned(),
                logo: Some("<svg/>".to_owned()),
            },
            today: "2027-02-10".to_owned(),
        };
        assert_eq!(career(&mut save), Ok(expected));
    }

    #[test]
    fn a_damaged_save_has_no_career() {
        assert_eq!(career(&mut Broken), Err(broken()));
    }
}
