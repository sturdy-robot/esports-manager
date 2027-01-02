# SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
#
# SPDX-License-Identifier: GPL-3.0-or-later

app-title = eSports Manager
app-version = Version { $version }
app-loading = Loading
app-failed = The game could not start this screen.
language-label = Language

theme-label = Theme
theme-help = System follows your device.
theme-system = System
theme-light = Light
theme-dark = Dark
theme-to-light = Use light colours
theme-to-dark = Use dark colours

# How a player feels about the team, from best to worst
morale-very-high = Very high
morale-high = High
morale-okay = Okay
morale-low = Low
morale-very-low = Very low

# How well a player has played lately, from best to worst
form-hot = Hot
form-good = Good
form-steady = Steady
form-poor = Poor
form-cold = Cold

# How a player did in one match, from worst to best
performance-terrible = Terrible
performance-bad = Bad
performance-good = Good
performance-awesome = Awesome
performance-excellent = Excellent
performance-perfect = Perfect

# How a match ended for a team. The letter fits in a small square.
result-won = Won
result-won-letter = W
result-drawn = Drawn
result-drawn-letter = D
result-lost = Lost
result-lost-letter = L
# $results is a list such as "Won, Lost, Won"
last-matches = Last matches, newest at the end: { $results }

# Beside a switch
switch-on = On
switch-off = Off

# A number with a button on each side
number-less = Decrease { $label }
number-more = Increase { $label }
number-wrong = Write a whole number from { $least } to { $most }.

# Under a search that found nothing
search-none-help = Check the spelling, or clear the search.

# People, and the states of a list
player-morale = Morale
player-ovr = OVR
ovr-look = OVR colours
ovr-look-help = Where you see how good a player is.
ovr-look-numbers = Coloured numbers
ovr-look-tiles = Coloured tiles
view-label = Show as
view-list = List
view-cards = Cards
state-retry = Try again

# What `esm validate` says.
world-package = { $title } { $version }
world-authors = Authors: { $authors }
world-licence = Licence: { $licence }
world-size =
    { $teams ->
        [one] { $teams } team
       *[other] { $teams } teams
    }, { $players ->
        [one] { $players } player
       *[other] { $players } players
    }, { $tournaments ->
        [one] { $tournaments } tournament
       *[other] { $tournaments } tournaments
    }
world-good = No problems found.
world-problems =
    { $count ->
        [one] { $count } problem found.
       *[other] { $count } problems found.
    }

# What is wrong with a file of a package. The file, line and field come before it.
problem-unreadable = The game can't read this. Check that it exists and that it is a text file.
problem-not-ron = The game doesn't read files like this one. A package has .ron files and pictures (.svg, .png, .jpg, .jpeg or .webp), and it can have a README.md and a LICENSE.
problem-no-manifest = This folder has no manifest.ron, so it isn't a package.
problem-unknown-format = This package uses format { $found }, which this version of the game can't read.
problem-repeated-package = { $id } is in this world twice.
problem-missing-package = This package needs { $id } to come before it.
problem-old-package = This package needs { $id } { $needed } or newer, and this world has { $found }.
problem-same-id = { $id } is already in { $first }. An id can be in a package only once.
problem-comma = A comma is missing before this.
problem-quote = This text has no closing quote.
problem-extra-text = There is something after the end.
problem-grammar = This isn't valid RON.
problem-number = Write a whole number here, without quotes.
problem-text = Write text here, between quotes.
problem-list = Write a list here, between [ and ].
problem-map = Write keys and values here, between {"{"} and {"}"}.
problem-fields = Write fields here, between ( and ).
problem-number-too-far = This number is too low or too high for this field.
problem-unknown-field = There is no field called { $found }. The fields are { $known }.
problem-missing-field = The field { $field } is missing.
problem-repeated = { $found } is written twice.
problem-unknown-option = { $found } isn't an option. The options are { $known }.
problem-name = Write a name of 1 to { $most } characters, with no space at either end.
problem-about = Write 1 to { $most } characters in one line, with no space at either end.
problem-tag = { $found } isn't a tag. Write two to four capital letters or digits, such as JAC.
problem-skill = A skill goes from { $least } to { $most }, and this is { $found }.
problem-count = Write a whole number from { $least } to { $most } here. This is { $found }.
problem-best-of = A match has 1, 3, 5 or { $most } games at most, and this is { $found }.
problem-tournament-id = { $found } isn't a tournament's id. Write it like tournament:cbloko.
problem-key = { $found } can't be used here. Write only lowercase letters, digits and _, such as split_1.
problem-date = { $found } isn't a date. Write the year, month and day, such as 2006-03-14.
problem-start-dates = The roster date has to come before the season date, and { $found } doesn't.
problem-country = { $found } isn't a country in the game. Write its ISO code, such as BR. For the United Kingdom, write GB-ENG, GB-SCT, GB-WLS or GB-NIR.
problem-language = { $found } isn't a language code. Write two or three lowercase letters, such as pt.
problem-region-id = { $found } isn't a region's id. Write it like region:brazil.
problem-background-id = { $found } isn't a background's id. Write it like background:analyst.
problem-portal-id = { $found } isn't a portal's id. Write it like portal:menos.
problem-scene-id = { $found } isn't a scene's id. Write it like scene:arena.
problem-story-id = { $found } isn't a story's id. Write it like story:sweep_again.
problem-storyline-id = { $found } isn't a storyline's id. Write it like storyline:sweep.
problem-excerpt-id = { $found } isn't an excerpt's id. Write it like excerpt:menos_result_1.
problem-quote-id = { $found } isn't a quote's id. Write it like quote:won_any_1.
problem-amount = Write a whole number above 0 here. This is { $found }.
problem-locale = { $found } isn't a language. Write it like en or pt-BR.
problem-colour = { $found } isn't a colour. Write it like #e5203a.
problem-other-portal = { $portal } doesn't write { $kind }. It writes { $writes }.
problem-facts-without-match = Only a scene for Results can need facts.
problem-two-subjects = An excerpt has a storyline or facts in when, and not both.
problem-detail-for-any = A Detail has to be about something. Give it a storyline, or facts in when.
problem-unknown-speaker = A quote by Player or Teammate needs a fact about a player in when. One by Winner or Loser can't have any.
problem-other-moment = { $fact } doesn't go here. Facts about trash talk are only for the parts and quotes of an article about it, and those can't have any others.
problem-not-in-quote = A quote by Talker needs short in every language of text: a few of its words for a title, exactly as they are there. No other quote has short.
problem-same-fact = { $fact } is here twice. Keep one of them.
problem-never-together = { $one } and { $other } are never true in the same match.
problem-missing-names = In { $language }, this text has to name { $names }, and it doesn't.
problem-no-part = { $portal } needs at least one { $part } that always fits, with no storyline, when, unless, side or harsh. A TauntTitle or TauntSummary can also be one for AboutPlayer and one for AboutTeam.
problem-no-part-after-win = { $portal } writes about trash talk after a win, so it needs at least one { $part } that always fits then, with JustWon alone in when and no unless. It can also be one with AboutPlayer and one with AboutTeam beside JustWon.
problem-no-shared-language = The excerpts of { $portal } need at least one language that all of them have.
problem-paragraphs = Write 1 to { $most } paragraphs.
problem-team-id = { $found } isn't a team's id. Write it like team:jacare.
problem-role-id = { $found } isn't a role's id. Write it like role:mid.
problem-player-id = { $found } isn't a player's id. Write it like player:pavio.
problem-package-id = { $found } isn't a package's id. Write it like package:base.
problem-version = { $found } isn't a version. Write three numbers, such as 1.2.0.
problem-no-such-thing = Nothing in this world has the id { $id }.
problem-no-such-picture = This package has no picture called { $path }. Write its path from the package's folder, such as teams/jacare.svg.
problem-not-a-picture = The game can't read this picture. It must be a real SVG, PNG, JPEG or WebP file.
problem-logo-not-svg = A logo must be an SVG picture, and { $path } isn't one.
problem-not-a-scene = A scene must be an SVG picture with a viewBox twice as wide as it is high, and { $path } isn't one.
problem-not-square = This picture is { $width } × { $height } pixels. It must be square.
problem-large-picture = This picture is { $side } × { $side } pixels. The most is { $most } × { $most }.
problem-big-picture = This picture is too big. The most is { $most } KB.
problem-empty = There must be something here.
problem-weekdays = Write each weekday once, and at least one, such as [Saturday, Sunday].
problem-team-count = This stage has { $found } teams. It needs from 2 to { $most }.
problem-no-such-stage = No stage before this one is called { $stage }.
problem-no-such-places = { $stage } has places 1 to { $most }. Write two of them, with the best one in from.
problem-place-twice = Place { $place } of { $stage } is in this list twice.
problem-starts-on-free-day = The first day isn't one of the weekdays in days.
problem-too-early = { $stage } ends on { $ends }, and this stage has to start after that.
problem-no-such-side = { $side } isn't here. Use a seed that this stage has, or a match that comes before.
problem-side-twice = { $side } is used twice, so a team would be in two places.
problem-side-unused = Nothing says where { $side } goes. Use it in a match or in ranking.
problem-match-too-early = The match { $match } must be on a later day than the matches that decide its teams.
problem-no-weights = Give at least one skill a weight above 0.
problem-no-start = Nothing in this world says when a career starts. Write it here, such as start: (season: "2027-01-04", roster: "2026-11-16").
problem-no-background = This world has no background for the user's coach. A package needs at least one, in backgrounds.

# The five roles of a MOBA. A mod can add others, with their own names.
role-top = Top
role-jungle = Jungle
role-mid = Mid
role-bot = Bot
role-support = Support

# The user's own team
career-failed = Your career couldn't be read.
career-failed-help = The game didn't change the save.
squad-failed = The squad couldn't be read.
squad-failed-help = Nothing was changed.
squad-players = Players
squad-average-age = Average age
squad-starters = Starters
squad-starters-none = No players yet
squad-starters-none-help = This team has nobody to play for it.
squad-substitutes = Substitutes
squad-substitutes-none = No substitutes yet
squad-substitutes-none-help = Everyone in this team is a starter.
squad-player = Player
squad-role = Role
squad-age = Age
squad-count = { NUMBER($count) }
squad-average-age-value = { NUMBER($age, maximumFractionDigits: 1) }

# The page of a player. $player is their nickname
player-others = Other players of the team
player-before = Previous: { $player }
player-after = Next: { $player }
player-unknown = This player isn't here
player-unknown-help = They may be from another career. Go back to the squad.
player-failed = This player's page couldn't open
player-failed-help = Your last save is safe.
player-nationality = Nationality
player-no-team = No team
player-languages = Languages
# $language is such as "English"
player-language =
    { $level ->
        [native] { $language } (native)
        [fluent] { $language } (fluent)
        [good] { $language } (good)
        [basic] { $language } (basic)
       *[very-basic] { $language } (a few words)
    }
player-overview = Overview
player-skills = Skills
player-talks = Talks
player-now = Right now
player-form = Form
player-personality = Personality
player-best-skills = Best skills
player-all-skills = All skills
player-moba-skills = MOBA skills
player-general-skills = General skills
player-ranges = You know a range for each skill. The real number is somewhere in it.
skill = Skill
skill-now = Now
# $role is such as "Mid"
skill-counts-for = Counts for { $role }
skill-counts =
    { $counts ->
        [high] A lot
        [medium] Some
        [low] A little
       *[none] Not at all
    }
skill-name =
    { $skill ->
        [mentality] Mentality
        [focus] Focus
        [tilt-resistance] Tilt resistance
        [communication] Communication
        [laning] Laning
        [farming] Farming
        [reflexes] Reflexes
        [accuracy] Accuracy
        [kiting] Kiting
        [positioning] Positioning
        [improvisation] Improvisation
        [support] Support
        [objective-control] Objective control
       *[game-sense] Game sense
    }
player-last-matches = Last matches
player-all-matches = All matches
player-matches-none = No matches yet
player-matches-none-help = The matches that { $player } plays will be here.
player-matches-won = Won
# Such as 7 – 6
player-games = Games won and lost
player-match-day = Date
player-match-against = Against
player-match-result = Result
# Kills, deaths and assists
player-match-kda = K/D/A
player-match-mark = { $player } played
player-kda = { $kills }/{ $deaths }/{ $assists }
player-kda-spoken =
    { $kills ->
        [one] { $kills } kill
       *[other] { $kills } kills
    }, { $deaths ->
        [one] { $deaths } death
       *[other] { $deaths } deaths
    }, { $assists ->
        [one] { $assists } assist
       *[other] { $assists } assists
    }
player-earlier-talks = Earlier talks
player-talks-none = No talks yet
player-talks-none-help = When { $player } wants to talk, you can answer here or in your inbox.

# The bars around every page
bars-main = Main
bars-collapse = Collapse the sidebar
bars-expand = Expand the sidebar

# The pages that the bars open
place-home = Home
place-inbox = Inbox
place-news = News
place-squad = Squad
place-practice = Practice
place-matches = Matches
place-staff = Staff
place-finances = Finances
place-talent = Talent
place-transfers = Transfers
place-tournaments = Tournaments
place-meta = Meta
place-champions = Champions
place-help = Help
place-settings = Settings
place-more = More
place-group-team = Team
place-group-market = Market
place-group-scene = Scene
# Read after a place's name, such as "Inbox, 3 need you"
place-waiting =
    { $count ->
        [one] { $count } needs you
       *[other] { $count } need you
    }

settings-display = Display
settings-leave = Main menu
settings-not-saved = The game couldn't save your settings.
settings-disk-full = The disk is full. Free some space, then try again.
settings-refused = Check that the game can write in its data folder, then try again.
settings-broken = The game couldn't read your settings.
# $file is the name of a file
settings-broken-help = It uses the defaults now. Your old file is still in the data folder, as { $file }.
settings-broken-read = Got it

# The main menu
menu-resume = Resume
menu-new = New game
menu-load = Load game
menu-editor = World Editor
menu-quit = Quit
menu-soon = Coming soon
menu-github = GitHub
menu-discord-soon = Discord, coming soon
menu-report-soon = Report a bug, coming soon
menu-no-browser = Your browser didn't open.
# $address is a web address
menu-no-browser-help = Go to { $address } yourself, or try again.

# The day it is in the game
career-today = { DATETIME($day, weekday: "long", day: "numeric", month: "long") }

# New game. The world and its people come from a package.
new-leave = Main menu
new-steps = Steps
# Read after a step that is finished
steps-done = { $step }, done
new-back = Back
new-next = Next
new-start = Start
new-starting = Starting your career
new-failed = Your career didn't start.
new-world-changed = The world changed or can't be read. Go back to the main menu and start again.
new-no-world = The game couldn't read its world.
new-no-world-help = Check that the folder called worlds is next to the game, then try again.
new-world = World
new-world-question = Which world?
new-world-base = Base world
new-world-ours = Comes with the game
new-world-season = { DATETIME($day, year: "numeric") } season, MOBA
new-world-size =
    { $leagues ->
        [one] One league
       *[other] { $leagues } leagues
    }, { $teams ->
        [one] { $teams } team
       *[other] { $teams } teams
    }.
new-world-teams =
    { $teams ->
        [one] { $teams } team
       *[other] { $teams } teams
    }
new-world-licence = Licence
new-world-install = Install a world
new-world-edit = Edit
region-brazil = Brazil
new-coach = Coach
new-coach-question = Who are you?
new-coach-picture = Picture
# The user's own picture of their coach
photo-own = Use my own
photo-another = Use another file
photo-opening = Opening your picture
photo-kinds = PNG, JPEG or WebP, up to { $most } MB.
photo-yours = Your own picture
photo-unknown = “{ $file }” isn't a PNG, JPEG or WebP picture. Save it as one of these and try again.
photo-damaged = The game can't open “{ $file }”. The file may be damaged. Choose another one.
photo-heavy = “{ $file }” is larger than { $most } MB. Save a smaller copy and try again.
photo-large = “{ $file }” has more than { $most } megapixels. Save a smaller copy and try again.
photo-too-small = “{ $file }” is too small. Each side needs at least { $least } pixels.
photo-question = Which part of your picture?
photo-help = Drag the square, or press where its middle should be.
photo-part = The part to keep. Arrow keys move it.
photo-size = Size
photo-smaller = Smaller
photo-larger = Larger
photo-pixels = { $side } × { $side } pixels
photo-move = Move
photo-left = Left
photo-right = Right
photo-up = Up
photo-down = Down
# The names of the buttons above when they can't go further
photo-smallest = { $name }. The square can't be smaller.
photo-largest = { $name }. The square can't be larger.
photo-edge = { $name }. The square is at the edge.
photo-in-game = In the game
photo-blurry = This picture is only { $width } × { $height } pixels, so it can look blurry when it's large.
photo-copy = The game keeps a copy of this square. Your file doesn't change.
dialog-cancel = Cancel
photo-use = Use this part
photo-cutting = Saving your picture
coach-job =
    { $pronouns ->
       *[they] Head coach
    }
new-coach-name = Name
new-coach-name-empty = Write your name.
new-coach-name-long = Write at most { $most } characters.
new-coach-name-refused = The game can't use this name. Change it in the coach step.
new-coach-pronouns = How should people refer to you?
new-coach-pronouns-help = Your picture doesn't change this.
new-coach-pronouns-empty = Choose one.
new-coach-country = Nationality
new-coach-country-example = Type a country
new-coach-country-empty = Choose a country from the list.
new-coach-country-count =
    { $count ->
        [one] { $count } country
       *[other] { $count } countries
    }
new-coach-country-none = No country called “{ $typed }”
new-coach-background = Your background
# The system has the names of all other countries
country-england = England
country-scotland = Scotland
country-wales = Wales
country-northern-ireland = Northern Ireland
# How people refer to someone
pronouns-she = She
pronouns-he = He
pronouns-they = They
background-analyst = Analyst
background-analyst-about = You prepared the drafts and reviewed the matches while someone else gave the interviews. Other coaches know your work. The fans don't.
background-assistant-coach = Former assistant coach
background-assistant-coach-about = You ran practice for years while the head coach did the talking. The players liked you. The job always went to someone else.
background-caster = Caster
background-caster-about = You spent years on air explaining what teams did wrong. Now you have to get it right, and all the clips are still online.
background-former-pro = Former pro
background-former-pro-about = You played for years, and people still bring up that one final. Half your players grew up watching you.
background-new-face = New face
background-new-face-about = You sent a lot of emails and one team wrote back. Nobody in the scene knows who you are.
background-solo-queue-legend = Solo queue legend
background-solo-queue-legend-about = You reached rank one so many times that pros complained about facing you. You've never been on a stage.
background-streamer = Streamer
background-streamer-about = You have more followers than some teams. Nobody is sure you can coach, but they'll all be watching.
# What a background changes, after an icon that says if it is good or bad
effect-close-rival-ranges = Rival players' OVR ranges are 3 points wide, not 5
effect-close-solo-queue-ranges = Solo queue players' OVR ranges are 3 points wide, not 5
effect-more-trust = Your players trust you a little more at first
effect-better-first-talks = Your first 1on1s go a little better
effect-better-team-talks = Your team talks work a little better
effect-patient-board = The board's mood drops more slowly after losses
effect-gain-fans = Your team gains some fans when you join
effect-less-trust = Your players trust you a little less at first
effect-less-trust-from-veterans = Players over 25 trust you a little less at first
effect-fewer-offers = You get fewer job offers at first
effect-harsher-news = The news is harsher after bad results
effect-impatient-board = The board's mood drops faster after losses
effect-lose-fans = Losing streaks cost your team more fans
# What each picture of a coach shows, for people who can't see it
picture-coach-1 = Black hair parted in the middle, black hoodie
picture-coach-2 = Black bob with a fringe, navy jacket
picture-coach-3 = Short dark curls, white T-shirt
picture-coach-4 = Long wavy brown hair, navy jersey
picture-coach-5 = Messy blond hair, headphones around the neck
picture-coach-6 = Long braids tied up, grey sweatshirt
picture-coach-7 = Dark hair swept back and a short beard, navy polo shirt
picture-coach-8 = Grey headscarf, navy sweatshirt
picture-coach-9 = Red hair in a bun, grey hoodie
picture-coach-10 = Short platinum hair and a hearing aid, green jacket
picture-coach-11 = Short hair, a beard and round glasses, grey sweatshirt
picture-coach-12 = Grey curls, green polo shirt
picture-coach-13 = Short black hair and thin glasses, white hoodie
picture-coach-14 = Copper-blonde ponytail and freckles, grey track jacket
picture-coach-15 = Shaved head and a goatee, green T-shirt
picture-coach-16 = Wavy pink hair to the shoulders, black T-shirt
picture-coach-17 = Dark wavy hair to the shoulders and a full beard, black denim jacket
picture-coach-18 = Rounded afro and large round glasses, white polo shirt
picture-coach-19 = Long straight black hair in a low ponytail, navy jersey
picture-coach-20 = Greying brown hair with a side parting, grey jumper over a shirt
picture-silhouette = Silhouette { $number }
new-team = Team
new-team-question = Which team?
new-team-region = Region
new-team-none = No teams
new-team-none-help = This world has no team to coach.
new-team-unemployed = No team
new-team-starters = Starting five
new-team-ranges = These are ranges until you work with them.
# An OVR that isn't known exactly
ovr-range = { $least }–{ $most }
new-when = Start
new-when-question = When do you start?
new-when-season = With the season
new-when-season-about = Play soon, with the roster as it is.
new-when-roster = Build the roster
new-when-roster-about = The transfer window is open. Scrims are rare in December, and the first match is in January.
new-when-day = { DATETIME($day, weekday: "long", day: "numeric", month: "long", year: "numeric") }
new-summary = Your career
new-summary-coach = { $name }, { $background }
# $what is the name of a step, such as World
new-summary-change = Change: { $what }

# Load game
saves-failed = The game couldn't look at your saves.
saves-failed-help = Check that it can read its data folder, then try again.
saves-none = No saves yet
saves-none-help = Your careers appear here.
saves-none-import = Your careers appear here. You can also bring a save from another device.
saves-unreadable = Can't be read
saves-unreadable-help = The game doesn't know whose career it is
saves-files =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
save-careers = Careers
save-career = Career
# One line in a list, with the team and the coach
save-career-name = { $team }, { $coach }
save-world-missing = { $title } { $version }, not installed
save-saves = Saves
save-first-day = First day
save-automatic = Automatic
# The day it is in the game
save-day = { DATETIME($day, weekday: "long", day: "numeric", month: "long", year: "numeric") }
# When the save was made, on this computer's clock
save-made =
    { $day ->
        [today] Today, { DATETIME($when, hour: "2-digit", minute: "2-digit") }
        [yesterday] Yesterday, { DATETIME($when, hour: "2-digit", minute: "2-digit") }
        [year] { DATETIME($when, day: "numeric", month: "long") }
       *[older] { DATETIME($when, day: "numeric", month: "long", year: "numeric") }
    }
save-load = Load
save-loading = Loading
save-broken = The game can't read this save
save-broken-help = This save may be damaged. You can still delete it.
save-broken-export = This save may be damaged. You can still export it for a bug report, or delete it.
save-copy = Copy the details
save-copied = Copied.
save-not-copied = The game couldn't copy it. Select the text and copy it yourself.
save-rename = Rename
save-renaming = Renaming
save-rename-question = Rename this save
save-name = Name
save-rename-help = A save with a name of your own is no longer automatic, so the game never replaces it.
save-bad-name = Write a name with 1 to { $most } characters.
save-rename-full = The disk is full, so the save kept its old name.
save-rename-refused = The save kept its old name. Check that the game can write to its data folder.
save-delete = Delete
save-deleting = Deleting
save-keep = Keep it
save-delete-question = Delete “{ $name }”?
save-delete-help =
    It is from { DATETIME($day, weekday: "long", day: "numeric", month: "long", year: "numeric") }. { $others ->
        [0] It is the only save of this career, so the career goes too.
        [one] Your other save of this career stays.
       *[other] Your other { $others } saves of this career stay.
    } You can't undo this.
save-delete-unreadable = The game can't tell what is in it. You can't undo this.
save-delete-career = Delete career
save-delete-career-question = Delete { $coach }'s career at { $team }?
save-delete-career-help =
    { $count ->
        [one] Its only save goes, from { DATETIME($first, day: "numeric", month: "long", year: "numeric") }.
       *[other] All { $count } saves go, from { DATETIME($first, day: "numeric", month: "long", year: "numeric") } to { DATETIME($last, day: "numeric", month: "long", year: "numeric") }.
    } You can't undo this.
save-delete-all =
    { $count ->
        [one] Delete the save
       *[other] Delete { $count } saves
    }
save-not-deleted = The game couldn't delete everything. Check that it can write to its data folder, then try again.

# Saves as files
# The name of a new file
save-file-name = { $coach }, { $team }, { DATETIME($day, day: "numeric", month: "long", year: "numeric") }
save-export = Export
save-exporting = Exporting
save-export-title = Export this save
# $file is the name of a file, here and below
save-exported = Exported “{ $file }”.
save-export-own-folder = That folder is the game's own, so a copy there could replace another save. Choose another folder.
save-export-full = That disk is full, so the game exported nothing.
save-export-refused = The game can't write there. Choose another folder.
save-import = Import
saves-import = Import a save
save-importing = Importing
save-imported = Imported “{ $name }” into { $coach }'s career.
save-import-already = You already have “{ $name }” from { $coach }'s career. It is selected.
save-import-not-a-save = “{ $file }” isn't a save of this game.
save-import-newer = “{ $file }” comes from a newer version of the game. Update the game, then import it again.
save-import-other-version = “{ $file }” comes from another version of the game, so this one can't read it.
save-import-damaged = The game can't read “{ $file }”.
save-import-full = The disk is full, so the game imported nothing.
save-import-refused = The game couldn't copy “{ $file }”. Check that it can write to its data folder.

# Tournaments
tournaments-failed = The game couldn't read your tournaments
tournaments-failed-help = Your save wasn't changed. Try again, or go back to the main menu.
tournaments-none = No tournaments
tournaments-none-help = The world of this career has none.
tournaments-leagues = Leagues
tournaments-league = League
tournaments-international = International
tournaments-event = Event
tournaments-region = Region
tournaments-teams = Teams
# What happens in a tournament today
tournaments-now = Now
tournaments-this-split = This split
# Read after the name of the league that the user's team plays in
tournaments-yours = your league
tournament-title = Tournament
tournament-failed = The game couldn't open this tournament
tournament-failed-help = Your save wasn't changed. Try again, or go back to the tournaments.
tournament-starts = Starts on { DATETIME($day, day: "numeric", month: "long") }
tournament-over = The season is over
tournament-dates = { DATETIME($first, day: "numeric", month: "long") } to { DATETIME($last, day: "numeric", month: "long") }
tournament-teams =
    { $teams ->
        [one] One team
       *[other] { $teams } teams
    }
# $region is a name, such as "Brazil"
tournament-region-teams =
    { $region }, { $teams ->
        [one] one team
       *[other] { $teams } teams
    }
# Read before the choice between "Cup", "Split 1" and so on
tournament-splits = Part of the season
# Read before the tabs, such as "Regular season" and "Playoffs"
tournament-stages = Stages
stage-dates = From { DATETIME($first, day: "numeric", month: "long") } to { DATETIME($last, day: "numeric", month: "long") }
stage-waits-for-teams = The teams come from the stage before it.
stage-waits-for-split = The calendar comes out when the split before it ends.
stage-table = Table
stage-all-days = All match days
standings-place = Place
# The head of a narrow column
standings-place-short = #
# Read after the name of the user's team
standings-yours = your team
standings-team = Team
standings-won = Won
standings-lost = Lost
standings-last = Last five
# Under the name of the stage that these places lead to
standings-skip =
    { $count ->
        [1] The first team skips round 1
        [2] The first two skip round 1
       *[other] The first { $count } skip round 1
    }
# $stage is the name of a later stage, such as "Playoffs"
standings-more =
    { $count ->
        [1] One more place in { $stage }
        [2] Two more places in { $stage }
       *[other] { $count } more places in { $stage }
    }
standings-out = Out
standings-out-note = The split ends here
match-day = Match day { $number }
match-day-today = Match day { $number }, today
match-day-date = { DATETIME($day, weekday: "long", day: "numeric", month: "long") }
match-best-of = Best of { $games }
match-score = { $first } – { $second }
# $hour is from 0 to 23
match-time = { $hour }:00

# A bracket
# $round is what people call a match. $number counts the other rounds.
# $first and $second are places, such as "5th"
bracket-round =
    { $round ->
        [final] Final
        [grand_final] Grand final
        [upper_final] Upper final
        [lower_final] Lower final
        [semifinal] Semifinal
        [quarterfinal] Quarterfinal
        [third_place] Third place
        [lower] Lower round { $number }
        [places] { $first } against { $second }
        [last_place] Last spot
       *[number] Round { $number }
    }
# Tells two matches with the same name apart, such as "Semifinal A"
bracket-one-of = { $match }{"\u00A0"}{ $letter }
bracket-winner =
    { $round ->
        [final] Winner of the final
        [grand_final] Winner of the grand final
        [upper_final] Winner of the upper final
        [lower_final] Winner of the lower final
        [semifinal] Winner of the semifinal
        [quarterfinal] Winner of the quarterfinal
        [third_place] Winner of the third place match
        [lower] Winner of lower round { $number }
        [places] Winner of { $first } against { $second }
        [last_place] Winner of the last spot
       *[number] Winner of round { $number }
    }
bracket-loser =
    { $round ->
        [final] Loser of the final
        [grand_final] Loser of the grand final
        [upper_final] Loser of the upper final
        [lower_final] Loser of the lower final
        [semifinal] Loser of the semifinal
        [quarterfinal] Loser of the quarterfinal
        [third_place] Loser of the third place match
        [lower] Loser of lower round { $number }
        [places] Loser of { $first } against { $second }
        [last_place] Loser of the last spot
       *[number] Loser of round { $number }
    }
# $place is a place such as "5th"
bracket-place = { $place }, { $stage }
# A place in the list of a tournament's teams
bracket-seed = Team { $number }
bracket-two-places = { $first } and { $last }
bracket-places = { $first } to { $last }
bracket-day = { DATETIME($day, day: "numeric", month: "short") }
bracket-today = Today
bracket-part =
    { $part ->
        [lower] Lower bracket
        [final] Final
       *[upper] Upper bracket
    }
# Read before the choice between both parts
bracket-parts = Part of the bracket
# $stage is the name of a later stage, such as "Playoffs"
bracket-winner-goes-on = The winner is in { $stage }
bracket-loser-is-out = The loser is out
bracket-how = How it works
bracket-gives-places =
    { $count ->
        [1] One place in { $stage }
        [2] Two places in { $stage }
       *[other] { $count } places in { $stage }
    }
bracket-gives-places-help = For the other teams, the split ends here.
# $places is such as "5th and 6th"
bracket-second-chance = { $places } get a second chance
bracket-second-chance-help = The loser of the first match plays again.
bracket-must-win =
    { $times ->
        [2] { $places } must win twice
       *[other] { $places } must win { $times } times
    }
bracket-must-win-help = One loss ends their split.
bracket-two-losses = One loss isn't the end
bracket-two-losses-help = A team that loses in the upper bracket moves to the lower one. A second loss sends it home.
bracket-one-loss = One loss is the end
bracket-one-loss-help = A team that loses can't win the title anymore.
bracket-skips-help = They had the best places ({ $stage }).

# The bars of a career
career-place = { place-ordinal } in <league>{ $league }</league>
# $stage is the play-in or the playoffs, in which the team still plays
career-stage = { $stage }, <league>{ $league }</league>
career-continue = Continue
# While time moves to the next day that needs the user
career-moving = Moving on
career-play-match = Play match
career-not-moved = The game couldn't save the next day.
career-damaged = This save is damaged. Load another one. { $detail }

# Home and the day of a match
# $place is a number, such as 1
place-ordinal =
    { $place ->
        [one] { $place }st
        [two] { $place }nd
        [few] { $place }rd
       *[other] { $place }th
    }
standings = Standings
next-match = Next match
next-match-none = No match ahead
next-match-none-help = Until there is one, time stops every Monday.
matches-failed = The game couldn't read your matches
matches-failed-help = Your save didn't change. Try again.
# $hour is from 0 to 23
match-today-at = Today, { $hour }:00
match-at = { DATETIME($day, weekday: "short", day: "numeric", month: "short") }, { $hour }:00
match-title = Match
# Read before the title of a match's page
match-teams = { $us } against { $them }.
match-leave = Back to Home
match-leave-help = You can go back to Home until the match starts.
match-rivals = What you know about { $team }
match-play = Play
match-playing = Playing
match-won = You won!
match-lost = You lost
match-deciding = Deciding game
# $part is a tournament, or a stage such as "Playoffs"
match-round-of = { $round }, { $part }
# Read in place of the large score
match-final = { $us } { $ours }, { $them } { $theirs }
match-changes = What changed
# $now and $before are places, such as "4th"
match-place-up = { $now }, up from { $before }
match-place-down = { $now }, down from { $before }
match-place-same = Still { $now }
# What comes next after a match of a bracket. $round is such as "Semifinal"
match-next = { $round } is next
match-next-help = On { DATETIME($day, weekday: "long", day: "numeric", month: "long") }
match-goes-on = You are in { $stage }
match-goes-on-help = Your place there is safe.
match-champion = You are the champions!
match-champion-help = Nobody is left to beat in this split.
match-out = Your split is over
match-out-help = The next one has its own calendar.
match-tie = One more game today
match-tie-help = You are level with { $team }, so a single game decides the place.
match-record = { $won } won and { $lost } lost
match-to-home = Back to Home

# The inbox
# Read when a message arrives
inbox-waiting =
    { $count ->
        [one] One message needs you
       *[other] { $count } messages need you
    }
inbox-open = Needs you
inbox-answered = Answered
inbox-none = Nobody needs you today
inbox-none-help = Continue moves on until someone does.
inbox-none-answered = No answers yet
inbox-none-answered-help = The result of each message will be here.
inbox-failed = The inbox couldn't open
inbox-failed-help = Your last save is safe, and no message is lost.
message-wants-to-talk = <player>{ $player }</player> wants to talk
# What the talk is about. $rival is the other team of the last match
message-topic =
    { $topic ->
        [losing-streak] Losses in a row
        [provoked] Trash talk from { $rival }
        [hurt-by-rival] Trash talk from { $rival }
       *[surprise-win] The win over { $rival }
    }
# What the player says. $wording is 0, 1 or 2, so they don't always say the same
message-opening =
    { $topic ->
        [losing-streak]
            { $wording ->
                [0] “Losing again hurt. I think it was my fault.”
                [1] “Another loss. I can't stop thinking about it.”
               *[2] “I don't know what's wrong with us. It's always the same mistakes.”
            }
       *[surprise-win]
            { $wording ->
                [0] “After { $rival }, I think we can beat anyone.”
                [1] “We beat { $rival }! It still hasn't sunk in.”
               *[2] “Did you see that? Nobody thought we'd beat { $rival }.”
            }
    }
message-due-today = Answer today
message-due-by = Answer by { DATETIME($day, weekday: "long") }
# $words is a list, such as "Hot-headed, hard-working"
message-known = { $words }.
message-unknown = You don't know { $player } well yet.
message-trust =
    { $trust ->
        [none] Doesn't trust you.
        [doubts] Has doubts about you.
        [some] Trusts you a little.
        [good] Trusts you.
       *[full] Trusts you completely.
    }
player-description =
    { $description ->
        [ambitious] ambitious
        [easy-going] easy-going
        [loyal] loyal
        [restless] restless
        [hot-headed] hot-headed
        [calm] calm
        [hard-working] hard-working
        [laid-back] laid-back
        [proud] proud
        [modest] modest
        [team-player] a team player
       *[reserved] reserved
    }
message-unanswered = If you don't answer, { $player } will feel ignored.
answer-listen = Listen
answer-encourage = Encourage
answer-be-direct = Be direct
answer-demand-more = Demand more
answer-saving = Talking
answer-not-saved = The game couldn't save your answer.
# What came of the talk
message-outcome =
    { $outcome ->
        [great] <player>{ $player }</player> feels much better
        [good] <player>{ $player }</player> feels heard
        [cold] <player>{ $player }</player> isn't convinced
        [bad] <player>{ $player }</player> is upset with you
       *[ignored] <player>{ $player }</player> feels ignored
    }
message-you =
    { $approach ->
        [listen] You listened
        [encourage] You encouraged
        [be-direct] You were direct
        [demand-more] You demanded more
       *[none] You didn't answer
    }
message-reply =
    { $approach ->
        [listen]
            { $outcome ->
                [great] “Thanks for letting me talk. I feel a lot lighter.”
                [good] “It helped just to say it out loud.”
                [cold] “That's it? You have nothing to say?”
               *[bad] “I wanted your help, and you just sat there.”
            }
        [encourage]
            { $outcome ->
                [great] “I needed to hear that. Count on me.”
                [good] “Thanks, coach. That helped.”
                [cold] “That's nice of you, but it doesn't change anything.”
               *[bad] “I don't need you to flatter me.”
            }
        [be-direct]
            { $outcome ->
                [great] “You're right. I'm glad someone finally said it.”
                [good] “Fair enough. I'll work on it.”
                [cold] “You could have put that more nicely.”
               *[bad] “I came here to talk, and you attack me?”
            }
       *[demand-more]
            { $outcome ->
                [great] “Good. I want more too. Let's go!”
                [good] “All right. I can do better.”
                [cold] “I'm already doing what I can.”
               *[bad] “Nothing is ever enough for you, is it?”
            }
    }
message-trust-title = Trust
message-trust-change =
    { $outcome ->
        [great] Trusts you more than before
        [good] Trusts you more than before
       *[other] Trusts you less than before
    }
message-left =
    { $count ->
        [0] No messages left.
        [one] One message left.
       *[other] { $count } messages left.
    }
message-next = Next message
message-from = From
message-about = About
message-answer = Your answer
message-when = When
message-outcome-title = What changed
message-day = { DATETIME($day, weekday: "short", day: "numeric", month: "short") }
message-answered =
    { $approach ->
        [listen] Listened
        [encourage] Encouraged
        [be-direct] Was direct
        [demand-more] Demanded more
       *[none] No answer
    }
message-result =
    { $outcome ->
        [great] Felt much better
        [good] Felt heard
        [cold] Wasn't convinced
        [bad] Got upset with you
       *[ignored] Felt ignored
    }
# Continue, with messages on their last day
leave-question =
    { $count ->
        [one] Leave a message unanswered?
       *[other] Leave { $count } messages unanswered?
    }
leave-effect = { $player } will feel ignored.
leave-help = You can't answer later.
leave-answer =
    { $count ->
        [one] Answer it
       *[other] Answer them
    }

# The news
article-read = Read the story
# $when is today, yesterday or older
article-day =
    { $when ->
        [today] Today
        [yesterday] Yesterday
       *[older] { DATETIME($day, day: "numeric", month: "long") }
    }
article-date = { DATETIME($day, weekday: "long", day: "numeric", month: "long") }
article-more = More from { $portal }
# What someone said, in an article.
quoted = “{ $text }”
article-unknown = This article isn't here
article-unknown-help = It may be from another career. Go back to the news.
# Below an article about trash talk. $wording is 0, 1 or 2, so people don't always say the same
provoked-read = <player>{ $player }</player> has read this
provoked-team-read = Your team has read this
provoked-line =
    { $reaction ->
        [motivated]
            { $wording ->
                [0] “Just read the interview with { $rival }. Honestly, I want to get on stage right now.”
                [1] “Saw the article, coach. Now I just want to practice even harder and win this match.”
               *[2] “Reading what { $rival } said only gave me more reason to win. I really want to play now.”
            }
        [unmoved]
            { $wording ->
                [0] “Yeah, I saw what { $rival } said. Doesn't bother me at all.”
                [1] “I read the article, coach. Interviews don't decide matches, so I'm not worried about it.”
               *[2] “Let { $rival } talk. I'm just thinking about our game plan for the match.”
            }
       *[hurt]
            { $wording ->
                [0] “I saw the interview with { $rival }. I keep thinking about what was said, even though I shouldn't.”
                [1] “Read the article. It actually got to me, coach, I won't pretend it didn't.”
               *[2] “What { $rival } said really bothered me. I'll deal with it before the match.”
            }
    }
provoked-reaction =
    { $reaction ->
        [motivated] More motivated for { DATETIME($day, weekday: "long") }
        [unmoved] Not bothered by it
       *[hurt] Lost some morale
    }
provoked-team = Everyone is more motivated for { DATETIME($day, weekday: "long") }
# The same after a defeat, when nobody knows whether the two teams meet again
provoked-line-after-defeat =
    { $reaction ->
        [motivated]
            { $wording ->
                [0] “Did you see what { $rival } said in that interview? Tell me we get to play them again.”
                [1] “Just read the article. No point replying, I just want to beat that team next time.”
               *[2] “I just read the interview. I really hope we get to play that team again soon.”
            }
        [unmoved]
            { $wording ->
                [0] “I read what { $rival } said. Honestly doesn't bother me at all, we lost.”
                [1] “Yeah, I saw the article. No big deal, we lost the match and that's all there is to it.”
               *[2] “{ $rival } can talk all they want in interviews. It doesn't matter to me, we lost.”
            }
       *[hurt]
            { $wording ->
                [0] “I read what { $rival } said after we lost. Not gonna lie, that really got to me.”
                [1] “Just saw the article, coach. Losing was already bad enough, and reading that didn't help.”
               *[2] “Reading what { $rival } said after losing actually bothered me a lot. Just wanted to be honest.”
            }
    }
provoked-reaction-after-defeat =
    { $reaction ->
        [motivated]
            { $split ->
                [over] Motivated, but the split is over
               *[on] More motivated if the teams meet again this split
            }
        [unmoved] Not bothered by it
       *[hurt] Lost some morale
    }
provoked-team-after-defeat =
    { $split ->
        [over] Everyone is motivated, but the split is over
       *[on] Everyone is more motivated if the teams meet again this split
    }
provoked-talk = Talk to { $player }
provoked-how = How do you talk to { $player }?
provoked-none-left = You can't start more talks today. You can talk again tomorrow.
provoked-reply =
    { $approach ->
        [listen]
            { $outcome ->
                [great] “I really liked that you asked me directly, coach. You actually let me say everything I wanted.”
                [good] “I appreciate you asking my thoughts on the article. Good talk.”
                [cold] “I don't really have anything to add on that article. Nothing to talk about.”
               *[bad] “Why are we even talking about that article? I'd rather just not discuss it.”
            }
        [encourage]
            { $outcome ->
                [great] “That really means a lot to me. Coming from you, it actually matters.”
                [good] “Always nice to hear that. Appreciate you saying it.”
                [cold] “Sure, I already know my own level. Saying it out loud doesn't do much.”
               *[bad] “Don't start complimenting me now, coach. It's annoying when you assume I need to hear that.”
            }
        [be-direct]
            { $outcome ->
                [great] “That's what I actually want to hear before a match. Clear things to fix, nothing else.”
                [good] “Yeah, those are fair points, coach. I'll do better on that in the match.”
                [cold] “I already knew all of that. Nothing you said was new to me.”
               *[bad] “Bad timing to talk about my mistakes. I don't want a list of what I do wrong right now.”
            }
       *[demand-more]
            { $outcome ->
                [great] “I want to win the next match too, coach. I really like that you expect it from me.”
                [good] “Yeah, I agree. Winning the next match is the plan.”
                [cold] “I want to win every match anyway. Saying that doesn't change how I play.”
               *[bad] “I didn't start any of this. Don't put extra pressure on me over an interview I had nothing to do with.”
            }
    }
# The same, from someone whom the provocation hurt
hurt-reply =
    { $approach ->
        [listen]
            { $outcome ->
                [great] “Thanks for letting me talk, coach. I feel much calmer now, that was what I needed.”
                [good] “It helped to talk about it a bit. I feel a little better about the match now.”
                [cold] “I said everything I wanted to say, but I don't feel any different.”
               *[bad] “Talking about the interview again only made me more upset. Now I feel worse.”
            }
        [encourage]
            { $outcome ->
                [great] “That really means a lot, coach. I trust my play again, I'm ready for the match.”
                [good] “Thanks, coach. Hearing you say you believe in my level actually helps.”
                [cold] “I get that you think I'm good, coach. That just doesn't really help right now.”
               *[bad] “That praise didn't sound real to me. Honestly, it just made me doubt myself more.”
            }
        [be-direct]
            { $outcome ->
                [great] “I needed that, coach. Having clear gameplay things to fix makes the match feel much simpler.”
                [good] “You're right about those mistakes. Working on them before the match will help.”
                [cold] “I get what I need to fix for the match. I just can't focus on that right now.”
               *[bad] “Listing what I do wrong right after that interview just made me feel much worse.”
            }
       *[demand-more]
            { $outcome ->
                [great] “That's what I wanted to hear, coach. I'm going to win on that stage.”
                [good] “Fair enough, winning on stage is what actually matters. I feel more focused now.”
                [cold] “Of course I want to win on stage. Asking me for that doesn't really change anything.”
               *[bad] “Telling me I have to win on stage right now just makes this harder. Now I feel even worse.”
            }
    }
provoker-title = <player>{ $player }</player> provoked { $team }
provoker-revenge = { $team } will want revenge on { DATETIME($day, weekday: "long") }
provoker-revenge-after-win =
    { $split ->
        [over] { $team } want revenge, but the split is over
       *[on] { $team } will want revenge if the teams meet again this split
    }
provoker-back = Back { $player }
provoker-tone-down = Ask to tone it down
provoker-quiet = If you ask for that, { $player } won't provoke anyone for { $days } days.
provoker-told =
    { $stand ->
        [back] You backed { $player }
       *[tone-down] You asked { $player } to tone it down
    }
provoker-reply =
    { $stand ->
        [back]
            { $wording ->
                [0] “Glad you support what I said, coach. Now we just have to prove it on stage.”
                [1] “Good to hear you're fine with it. I meant every word in that interview.”
               *[2] “Appreciate that. I don't regret saying it, and it feels good knowing you agree.”
            }
       *[tone-down]
            { $wording ->
                [0] “Alright, coach, I'll stop. Just feels a bit strict, honestly.”
                [1] “Fine, I'll keep my interviews quiet from now on. I still think it wasn't that bad.”
               *[2] “Okay, I won't do it again. I just wish I could say what I actually think.”
            }
    }
provoker-backed-after-win =
    { $wording ->
        [0] “Good to hear you agree, coach. We won, so I wasn't going to stay quiet in that interview.”
        [1] “Thanks for supporting me on this. I thought you might tell me not to say things like that.”
       *[2] “Appreciate that. It's nice to know you're okay with what I said after the win.”
    }
news-older = Show older news
news-none = No news yet
news-none-help = The first stories come with the first matches.
news-failed = The news couldn't open
news-failed-help = Your last save is safe. Try again.
