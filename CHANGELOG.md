# Changelog

All notable changes to Corporate Warfare are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the policy in
[docs/RELEASING.md](docs/RELEASING.md): patch for minor updates and fixes, minor for big
features, major for wide feature releases or upgrades.

Every pull request that changes the game, the app, content or tooling adds its entry under
**Unreleased** in the same pull request. A release moves those entries under a new version
heading.

## [Unreleased]

### Added

- A single "What to do now" advisor across the game: at most three prioritized cards (Urgent, Fix leak, Grow, Compete) drawn from the engine's own figures, each with a plain-English headline, a one-sentence why, the estimated weekly gain or money at stake, and a button that opens the matching dialog already filled in without changing anything by itself. It appears on Overview and behind a "What now?" button in the desktop and phone top strips. When everything is healthy it says so and offers Advance 4 weeks and View Openings instead of staying silent or nagging.
- Plain-English explanations for the terms players ask about most, including division vs plant, cash vs profit, load, room to build, payback weeks, transfer price, escrow, voting control vs ownership, raid grace, debt coverage and arrears. On phones and desktops tapping a figure or its "?" chip now shows the explanation, not only hovering.
- New career explains what each way of starting means, including that founding your own company is the recommended first game and that At the helm takes over a firm with existing plants, rivals and debt.

### Changed

- The tutorial is now six outcome-based milestones instead of ten page visits: read your company, run your first weeks, fix one margin lever, pick your goal, expand into demand, and spot a rival and defend. The Command Center search step is no longer part of the beginner tutorial. Old tutorial progress carries over so existing players are not shown it again.
- The 2.0 navigation shows the core loop first and puts infrequent tools behind a "More tools" shelf. The old Office room and Old markets page duplicates are retired, and their names still resolve through Ctrl K (Find) so old habits keep working.
- On phones at most one compact contextual banner sits above the body (a pause that needs an answer takes priority over the tutorial step), and the back bar grows to 48 dp to meet touch-target guidance.

### Fixed

- On Android phones the tutorial's Show me button now opens Career, Raids and Openings instead of doing nothing, and the shell shares one page map with the desktop layout.
- On Android the game closed the first time it opened one of the new tables (plants, goods, rivals and the others). Row keys are now kept in a form Android can save.

## [2.0.2] - 2026-11-13

### Added

- The Mac game can update itself from inside the game. When a newer version is out, a calm banner on the main menu says "Version X is out" with "Sign in to Lakeside to download" (or "Download" once you are signed in). Sign in with your A House Divided login or Discord in your browser, and the game downloads the Mac disk image through your Lakeside library, checks it is the exact file Lakeside published, saves it to Downloads and opens it; drag the app into Applications and your saves are kept. If your account does not include Corporate Warfare it says so and offers Buy, and if Lakeside cannot be reached it says so and the game keeps working. Settings has a "Check for updates" button, and "Signed in to Lakeside as <name>" with "Sign out of Lakeside" once you are signed in. The sign-in is kept in the Mac Keychain (only for the session if the Keychain is not available) and lasts 30 days. iPhone and iPad are unchanged, and started from the Lakeside launcher the game leaves updates to the launcher.

- Double-tap the map to zoom in about three times on the spot you tapped, and tap with two fingers to zoom back out. Double-tap a region that is already selected to fly straight to the zoom where plant models are easy to see. A single tap still selects.

### Fixed

- On a phone or tablet, plant models on the 3D map are drawn at the same size in points as on a desktop screen. On a high resolution screen they came out too small to read.
- The round launcher icon now uses the same adaptive layers as the square one, so Android 8 and later no longer draws it in a white circle, and themed icons on Android 13 and later work for both shapes.
- Back on Android now works in the places it did not: it steps back through the first-run setup, closes the What's new panel, dismisses the end of career screen (same as Keep playing), and on a tablet opens the game menu instead of leaving the game.
- The end of career screen no longer sits under the status or navigation bar on Android 15 and later.

### Changed

- Tables on iPad and Mac. Plants and Finance (beside the Office) and Goods, Rivals and Regions (under Markets) are now sortable tables like the desktop game: tap a heading to sort and tap it again to reverse, pick columns by topic and show a figure as its change, change in percent or trend, search, and filter by owner (you, rivals or all), sector, region or state, or a figure above or below a number (type `price>10` in the search and press Return for the same). A Week, Quarter, Year or Career choice sets how far back every change and trend looks. Each table has the desktop's built-in views (Overview, Prices, Supply and so on), and you can save your own under a name; views are kept on the device, never in your saves. On a Mac the arrow keys move through the rows, Return opens one and Command F jumps to the search. Tapping a row opens the same detail as before (the market, the region dossier, the company page or the division). The region boards are still under Markets as Boards. The iPhone keeps its current screens.

### Store listing

- Added the Google Play listing copy, a feature graphic built from the game's own art, and a manual workflow that plays the App Store career on an Android emulator and saves phone and tablet screenshots. Nothing changes in the game itself.

## [2.0.1] - 2026-11-13

### Added

- Update the paid game from inside the game. When a new version is out and its installer is not a public download, Update now asks you to sign in to Lakeside in your browser (with your A House Divided login or Discord), then downloads the new version through your Lakeside library, checks it is the exact file Lakeside published, backs up your saves and installs it. If your account does not include Corporate Warfare it says so and offers Buy; if Lakeside cannot be reached it says so and keeps the Get it button, and the game keeps working as before. On Windows the new version installs and the game reopens; on Linux the AppImage is replaced for the next start (or the .deb is saved with its install command). The sign-in is kept in Windows Credential Manager or the Linux Secret Service (only for the session if neither is available), never in a file or in your saves, and lasts 30 days. Settings, Data and privacy shows "Signed in to Lakeside as <name>" with Sign out once you are signed in. Started from the Lakeside launcher, nothing changes: the launcher updates the game.

### Fixed

- When a new version is out but is not a public download, the updater now says where to get it and has a Get it button that opens the Corporate Warfare page in your Lakeside library, instead of only saying it is delivered elsewhere.

### Changed

- Tester previews no longer put their installers on the public GitHub page; testers get them through the Lakeside signed-in download, like the full game.

## [2.0.0] - 2026-11-13

### Fixed
- The 3D map is now the one map everywhere it can draw. The map docked beside a page, the Freight mode (its lanes now sit on the 3D ground) and every zoom down to the globe all use it, and the hand-over to the globe happens at one zoom with no frame of both or of neither. The classic map remains only for the globe and for computers with no usable graphics card.
- No more black while moving the map. The 3D map takes over only once it has a finished picture for the view, it keeps a picture ready while you zoom toward it, and the globe redraws whole when it takes back over. Trees and city buildings for the next zoom step are built ahead, and the last complete set stands in while a new one finishes, so the view never shows gaps.
- Opening a second map view (the docked map, or the map page again) no longer rebuilds the whole scene, so it shows the 3D map much sooner.
- On a phone, the save browser's rows and the scenario cards no longer clip: long save and scenario names end in an ellipsis, the two lines of detail may wrap, and the New career here and Customize buttons drop to a second line when they do not both fit.
- The main menu's scenario outlines and labels were drawn off the globe, out in space to its left. The globe and every layer on it now share one position at every window size, and the globe turns to face the scenario of your latest save, so that scenario's outline is always on the visible side.
- New career, at the helm: the sales column is left out when no company has sales yet instead of showing dashes, and the chosen company now has a full description beside the list: sector, region, plants, workers, price of control and what the board will expect of you, read from the engine.

Corporate Warfare 2.0 is the biggest change since the first release. The company you run now has a goal and an ending, the rivals build and fail and raid on the same rules you do, prices move for reasons you can read, and the desktop game has a new layout built around tables you can shape. Saves from every earlier version still open and play on as before: a game started without a career stays a sandbox.

### Added

- The 3D map is the default on iPhone, iPad and Mac too, as it already was on desktop, and you can zoom in much further on every platform: down to about 6 km across a phone screen, close enough to see each plant's model. The classic flat map is still in Settings, Graphics, "3D map".
- What's new after an update: the first time you open the main menu after the game updates, a small panel lists the top five changes of the new version, with Close and Full changelog (the whole changelog in a scrolling view). It shows once for each version and never on a first install.
- Settings, Controls and keys: the clock keys (Space, N, 1, 2, 3) and the page keys (F1 to F9) can be changed. Click a key, press the new one, and a key that is already in use is refused with a message that says what it is used for. Reset section puts the original keys back. Esc, Ctrl K and Ctrl M stay fixed, and the version 1 page layout keeps its own F keys.
- New career, founding your own company: the last step now has a company name field, filled with a suggestion you can change. The game checks it in plain words (not empty, no line breaks, at most 40 characters) and Start career waits until it is acceptable. The founding form on the first turn opens with that name. There is no company colour to pick yet, because the game has none.
- The game now works with the Lakeside launcher on Windows and Linux. When the launcher starts the game, it keeps the game up to date, so the game's own update checks, channel choice and version list switch off and Settings, Updates says so in plain words. If you are signed in to the launcher, the main menu and Settings show "Signed in as your name". Nothing else changes: you never need an account, the game never checks that you own it, and it plays fully offline. Anonymous statistics are untouched and are never linked to your account. See docs/rules/LAUNCHER.md.
- The game's own updater now checks the SHA-256 checksum of a download against the one GitHub publishes, and throws away and refuses a file that does not match. Older releases that publish no checksum still install after the size check, and the update panel says so.
- A release that has no installer attached now tells you that version is delivered through the Lakeside launcher or your store, instead of showing an error.
- Full releases no longer put their installers on the public release page by default. The installers and a checksum list are kept as workflow files for the Lakeside side to collect. Tester previews are unchanged. See docs/RELEASING.md.
- The main menu, new career, settings and first run are rebuilt. Continue sits at the top with the last save's company, scenario, game date, net worth, ambition and medal, and time played. Load is a save browser: every save in a grid you can sort by name, scenario, game date, net worth, medal, play time, version or when it was saved, with Rename, Duplicate, Export, Import and Delete. Scenarios shows the four with their start year and what makes each different, plus your own. New career runs in five steps (scenario, how you start, ambition, world, chief) with a summary line, Back and Next always in the same place, and Quick start on every step; the starting capital for each difficulty comes from the engine. Settings has sections down the side, a search box that finds any setting, a sentence on what each one does, Reset section and Reset all, and says plainly whether this machine can run the 3D map. The game menu (Escape) shows the save's name and when it was last saved and adds Save as and Load. First run ends by opening New career.
- Edges on the 3D map are smoothed, so roads, coastlines and buildings are clean lines that do not crawl or shimmer when the map moves.
- Roads are proper ribbons whose width follows the zoom smoothly: highways have a light carriageway inside a darker edge, with centre dashes when you are close, and main roads are a clear light line.
- Every sector's plant now uses the new model shapes: pitched hangar and terrace roofs, a radar dome, round masts and chillers, a crowned finance tower, conifers, and heaps that look like heaps.
- Cities on the 3D map are full of buildings up close: low houses with pitched roofs in the suburbs, mid-rise blocks in the inner city, sheds in the industrial districts and towers downtown, each on its own city block and never on a street, on water or on a plant's ground. They stay in place at a fixed size and thin out by number as you pull back.
- The 3D map is now the map. It is on by default (Settings, Graphics, "3D map"; the classic flat map stays for computers with no usable graphics card). A plant keeps its true size up close and never shrinks below a readable size as you pull back, and plants stand far enough apart that they never overlap or stand in the water.
- Plant models are built from proper solids instead of stacked boxes: round tanks and silos with domed lids, waisted cooling towers, round banded chimneys, sawtooth factory roofs and pitched barn roofs.
- City streets lie on a fixed grid of the real world, with blocks about 150 metres across, so a city is the same city at every zoom. The small streets drop out as you pull back, then the avenues.
- Coastlines and the edges between forest, fields and city are smooth rounded lines instead of staircases of squares.
**Careers**

- Careers have a start, a goal and an ending. When you start a new game you can take the helm of an established company instead of founding one: the game offers three companies from the middle of the league, in different industries where it can, with their value, sales, plants, workforce and the price of control. You buy a controlling block from the company's outside shareholders at the opening share price, so they are paid and nothing is made out of thin air. If your usual starting fortune cannot pay for control, it is raised to just cover the block and the game says so. The old chief executive steps down, the board stays, and from the first week the company is yours.
- You choose what you play for, over five, ten or twenty years, and each goal has bronze, silver and gold. Richest grows your own fortune: over ten years bronze, silver and gold take 17, 25 and 40 times your starting fortune in Great Lakes, 11, 16 and 25 in Texas, 4.5, 8 and 15 in Silicon Valley, and 8.3, 15 and 25 in the Ruhr (five and twenty year careers scale the same way; when you take the helm, growth counts from what you own just after buying control). Biggest runs the largest company: a founder earns bronze in the top half of the league, silver in the top ten and gold in the top three, and a player who took the helm needs the top ten, the top three and first place. Dominant makes an industry yours: 20, 30 and 40 percent of its output for four quarters in a row. Survivor keeps a solvent company, in the top half for silver and the top quarter for gold. A game started without these options plays exactly as before, including the five-year score.
- Every quarter you are told where you stand and what the next medal needs. The line also appears in the weekly brief, and the paper reports how your career ended.
- A career can be lost at any time: with no company and too little money to found one, if a rival takes control of your company, or if your board removes you after a long run of losses. The board warns you first, and a profitable month restores its confidence. A board you control cannot remove you: while you hold half or more of the votes it can only warn you, and the market does the rest through your credit, your share price, activist shareholders and your lenders.
- When a career ends, a full screen shows the medal and the ambition, a one-sentence verdict, the year by year record, the moments that mattered, and three ways on: start a new career, keep playing in this world, or go to the main menu. You can open it again from Career and from the Hall of Careers. The apps can read the companies on offer, start a career with a start, an ambition and a length, read where the career stands each week and read the summary at the end.
- The new-game screen has the career choices. Each company on offer shows its rank, sector, value, a year's sales, plants, workers, the price of control and the fortune the start gives, saying so when that fortune was scaled up to pay for control. Each ambition shows what bronze, silver and gold take in plain words, and the length is 5, 10 or 20 years. The medal wording and the lengths come from the game's own content, and the screen still shows the Great Lakes figures for Richest while the career screen during play shows those for your scenario. Leaving everything alone starts the game as before.

**The 2.0 layout**

- The new layout now runs on phones too, and is the default there. A bar at the bottom has Map, Company, Markets, Rivals and More. Each of the first four opens its places as a plain list with the key figure of each place beside it (your quarter's profit, your cash, how many plants you run, your league rank, the economy's phase), and More holds the world and you places, Settings and the game menu. The top strip is folded: cash, profit, the date, speed and Next week are always in view, and a small arrow pulls down the rest (share price, rank, net worth, the four week cash forecast, the economy, the timeframe and the focus). A bell with a count opens the alert rail (Needs you, Watch and Feed) as a full screen, and a magnifying glass opens Find. A row you tap in a grid opens its detail as a page with a back arrow instead of squeezing it beside the list, and the back button goes up one level at a time and opens the game menu on the map instead of leaving the game. The tutorial's Show me steps open the right place. Rows in a grid now show their figures in the same three columns on every row, each under its label, which fixes figures that did not line up. The classic five tab layout stays under Settings, Classic layout, for this release.
- The new layout is the default on desktop. A strip along the top always shows cash, profit, cash in four weeks, the share price, your place in the league by market value, net worth, the economy, the date and the time controls, and each figure opens the page behind it. Pages are grouped by what you run (Company, Markets, Rivals, World, You), the map docks beside any page with Ctrl M, Ctrl K opens the actions palette, and a rail on the right lists only things you can act on. Every page of the old layout has a place in it, and anything that has no new home yet opens inside the new frame. If you prefer the old layout, switch on "Classic layout" in Settings; it is kept for this release only. The tutorial's "Show me" opens the right place in the new layout.
- Every table sorts by any column, filters, keeps its header in view, lines figures up, shows a breakdown of the row under the pointer, moves with the arrow keys and lets you choose its columns. On a phone the same table becomes two-line rows with the same sort and filter.
- Tables can be shaped and kept. Every table has one control bar in the same order: View, Scope, Timeframe, Search, Filter, Columns and a menu for the rest. Each screen comes with ready views (Goods: Overview, Prices, Supply, My business, Trade; League: Overview, Finance, Shares, Against me; Divisions: Overview, Operations, Money) and any change marks the view as changed, with Save, Save as and Reset. Saved views live in the settings, not the save, so they carry to your next career, and the number keys 1 to 9 switch between them. A view can be copied and added again to share it.
- Scope narrows a table to your own rows, a sector or a region, or several ticked together, with a total of what is shown. One timeframe in the top strip (4 weeks, 13 weeks, a year, five years or everything) drives every change, percent, trend and bar, a table can keep its own, and the choice is remembered. A compare setting puts the average over the timeframe against the period before or the same weeks a year earlier. A focus (a sector, a region or your own) can be pinned from any Scope menu: it shows in the top strip and every table it applies to follows it.
- Filters show as chips under the bar: click a sector or region cell for only this or not this, pick a column under Filter for a range or the top or bottom few, or type terms such as sector:chemicals price>10 mine and press Enter. Columns can show a figure, its change, its change in percent, a trend, a bar or its rank, and rows can be grouped by sector or region with subtotals. A table copies itself for a spreadsheet, and rows can be compact or comfortable.
- The tables reach back five years: goods made, sold, imported, exported, in stock and your share, prices and share prices week by week, each division's share, margin and earnings, and every company's debt (weekly for a year, by quarter before that). A change the game keeps no history for is not offered, and a timeframe longer than the history kept shows a dash instead of a guess.
- Clicking a figure with a history opens its breakdown with its own period buttons; Ctrl-click or a long press puts it in a side pane, where a pinned pane stays so two can be compared. Right-click or hold a heading for its own menu (sort, show as, filter, group, hide). Ctrl-click or hold rows to mark them and chart them together.
- Goods and companies can be starred: starred rows lead their tables. The rail on the right has three tabs, Needs you (decisions, company alerts, unread letters, raids and rival moves), Watch (each starred item with its price and change over the timeframe) and Feed (raids and rival moves), and folds to three marks with counts. A starred good or company can carry one alert (price above or below a level) that shows under Needs you. Ctrl K finds places, goods, companies, divisions, saved views and actions in one list.
- The company overview, the goods market and the league table are dense tables: every division, product line and period of results with the picked division's operations beside them; every good with price, change, trend, made, sold, sell-through, stock, imports, exports and your share, with the good's sellers and buyers beside it; and every company ranked with revenue, profit, margin, cash, debt, share price, trend and value, with a dossier and your head to head beside it.
- Ten more screens use the new look: Regions, Freight and lanes, Activity, Deals and stakes, Economy, Politics and laws, Timeline and Letters are new grids, the stock exchange is folded into the League table, and The paper keeps its layout. Each has a few ready-made views, a scope, the timeframe from the top strip where the game keeps history, a side pane instead of a pop-up, and a phone layout. Regions shows every region's wages, skills, roads, power, what households go without, migration, your plants and the strongest rival, with Build here. Freight shows every lane with how full it is and its price, with reserve and shipping policy beside it. Activity lists raids, rival moves, mergers and plants for sale together. Deals and stakes lists open deals, shares you hold and who holds yours, with answer, fund and withdraw buttons. Economy shows the economy as figures that follow the timeframe, with world price families and shocks. Politics lists governors, laws and public tenders with a bid button. Letters pins decisions at the top. The old pages stay reachable.
- Company, portfolio and career screens use the same grid look. Finance shows the income statement, balance sheet, cash flow and ratios with the periods across the top (weeks, quarters or years to match the timeframe), beside your debt and who owns the company, with Borrow, Issue a bond, Repay, Issue or buy back shares and Pay a dividend one click away. People lists your executives with Hire, Dismiss and Poach, the people you could hire, the board's open votes and the union. Plants has one row per plant across all your companies with how hard it works, what holds it back and Expand, Mothball, Reopen, Retool and List for sale. Research keeps the ladder and adds a list of every level. Portfolio, Career and the Hall of Careers get the same bar, saved views and phone layout as the rest, and pages without anything to act on, such as bonds you do not hold, are left out. Career shows your ambition, medal, rank, what the next medal needs, the board's warning and a year by year record.
- Three screens are new: Openings (where a new plant would pay, by sector, by region or fastest payback, with Build here), Auctions and listings (plants on offer, with bid, accept, withdraw and list a site filled in) and Raids (campaigns against you, by you and between rivals, with Defend).

**Capacity is the contest**

- A new plant costs what building costs today: its catalogue price follows the general price level and the current prices of steel, building materials and construction, and is fixed when you order it, so a commodity boom makes new mills dearer for everyone, not just their output.
- Rival companies build where you could. They read the same signal you see on the sector board (for goods, the imports a home plant would replace; for services and shops, the households in a region who found no seller), wait for proof if they are cautious or move early if they are builders, and companies with spare cash open new businesses where a large gap stays open. Rivals that see room for several blocks build one plant the size of the gap (up to eight blocks) instead of a string of one-block plants. Big companies no longer stop at four plants; each plant past four must pay back a little faster. Raiding is left to the aggressive temperaments; builders and the cautious compete by building.
- Rival companies close plants that lose money and pay out cash they have no use for, as they were always meant to (those rules only ran in tests before). Over a decade rivals mothball several times as many losing plants, which leaves room for whoever builds next, and return idle cash to their owners instead of sitting on it, so a company that stops investing stops growing. Regions short of clinics, phone networks and shops now fill up over the decade instead of going without.
- Openings are honest about inputs: a plant is rated only on the share of its output it could get the inputs for (what the corridor exports, what home plants leave idle and what its own region's ports can still bring in, less what other buyers already lack), so a shop in a region short of goods no longer looks like a gold mine.
- Shops and household services are real markets at the start. Households in every scenario ask the named companies for about a third more groceries, goods, clinics, phone networks, software and real estate services than those companies' opening plants can supply, where before they asked for fifteen to thirty times more and almost all of it went without. Where a company already sells, households buy most of what they want from it; elsewhere a smaller slice goes without, which is the room a new store or clinic builds into. The rest of the household budget is spent outside the game's companies and stays in savings, so no money appears or disappears. Opening sales are unchanged. Household demand is never more than households can pay for at today's price, and money they could not spend for want of a seller goes back into their savings. A market that has named sellers opens close to balance (about one household in ten going without), and the empty regions nobody serves are where the room to build is.
- A new business can sell what the sector board promised it. An opening now counts only what its market, its inputs and the local workforce allow, a new company offers at least the going wage, and households whose usual seller has run out buy from a seller who still has stock. Division reports count a division's sales in every market it serves, not only its home region. Markets that are well served grow: households move a few percent a quarter more of their spending to the companies that serve them, up to what their budget for it buys.
- Demand rises and falls with the economy. In a recession orders for steel, building materials, vehicles, machines and advertising drop hard, food, care and utilities barely move, and goods bought to invest also follow how easy credit is. The market screen says why ("recession: orders for steel are down 14 percent").

**Plants change hands**

- When a company goes bust, its plants are auctioned instead of simply vanishing. Each plant that could still run is offered for four weeks, and the best bid at the deadline buys it as a working plant with its staff. A plant nobody bids more than its scrap value for (40 percent of its book value) is scrapped as before, and everything a plant fetches goes to the failed company's lenders and other creditors in the usual order before shareholders see anything. A company in liquidation stops paying interest while its plants are on offer, and its debts are settled from the estate when the last plant is sold. Goods still on their way to a company when it fails are sold with the rest of its stock, so they no longer arrive in the dead company's warehouse and run up storage fees out of the creditors' money.
- You can bid. When a company enters liquidation you get a letter from the liquidator and an alert listing each plant, its book and scrap value, what it would earn your company a week, and the deadline. Bid a price through one of your companies, and if yours is the best bid when the time is up the plant is yours. Bids are sealed, so you see the rivals' bids only on your own sales.
- You can put one of your own plants up for sale. It keeps running for the four weeks, then you see every bid and either accept the best or keep the plant. Rivals list plants they have kept closed for half a year the same way, so you can bid for those too, and they sell to the best bid.
- Selling a plant needs a buyer. Until now a plant you sold paid you 40 percent of its book value out of thin air. Now it is offered to the rival companies that could run it at a profit and can pay; the best offer buys it, the cash comes out of the buyer's pocket, and the plant keeps running under its new owner, staff and all. A company bids no more than the plant would earn it over the time it gives a new plant to pay back, no more than building the same plant would cost today allowing for its age, and no more than its spare cash. Before you sell you can see every offer and what the plant stands at on your books. If nobody wants it, it is written off for nothing. Rivals sell a losing plant to a company that wants it instead of leaving it closed for ever.
- Winding a company down works the same way: its idle plants go to the four week auction, its lenders are still paid in full and its shareholders get everything left, including whatever the plants fetched above scrap. To see the bids and choose, list the plant first.
- Mergers: rival companies fold in a company they own nine tenths of. They pay the last outside shareholders fair value in cash (you get a letter if you were one of them), take over its plants, debts and contracts, and the paper reports it. A rival does this at most once a year, only with the cash to spare, and never after a competition review or a remedy on a deal between the two. You can do the same with a company you own nine tenths of, however you came to own it.
- The apps send all five new orders (bid for a plant, put a plant up for sale, accept the best bid, take a plant off the market, fold in a company) from the Command Center, and can read the list of plants on offer and the raids waiting to be decided. The auction time is part of the game data's fingerprint; older saves still load.

**Raids with a warning**

- Raids are announced four weeks ahead. A rival that wants part of your business has to say so first: its budget is locked up the day it announces, and the raid is decided four weeks later against the defence you have by then, so raising your marketing during the warning really does cut its chance.
- You get an alert naming the raider, the business and region, how many blocks are at stake, their chance today, the weeks left and what extra marketing would cost and do. The raider writes to you in its own voice, and the paper reports raids announced between rivals.
- Your own raids work the same way: they are announced, you can see them waiting, and you can call one off (the budget is lost all the same). Rivals answer a raid on them in character, raising their marketing if it is worth it to them or letting the block go, and a raider allows for the target fighting back before it commits its budget.
- A company's only block is far harder to take: the chance falls as the share of the whole company at stake grows, so a long-shot raid can no longer wipe out a one-block company.
- When a raid is decided the alert names the raider, the business and region, what was taken or that it failed, the raider's chance, and what extra marketing would cost to cut that chance. If a raid takes the last block of your only business, the alert and the raider's letter say so plainly and point to the ways on: build a new plant, or found a new company with your personal cash. A company whose whole business is one block also gets a standing warning once its opening protection has ended, with the chance a well-funded rival would have and the cost of a stronger defence. Raid odds and prices are otherwise unchanged.

**Prices that move**

- Raw materials and manufactured goods follow the outside world's price and inflation instead of sitting at their opening price, so a world steel boom or an oil bust reaches the corridor.
- World prices have weather. In a game that plays history with variance (now the default for every scenario and for custom games) oil, gas, coal, metals, grain, fertilizer, chemicals, timber, rare earths, building materials, components, power and manufactured goods each drift around their historical path week to week, commodities a lot and manufactured goods a little, so a traded good's price now moves 15 to 21 percent within a typical year instead of 4 to 12. The dated history still shows through: the 1986 oil collapse in Texas is still a collapse in every game. When the world pushes a price well off its path the price reason says why, for example "A cold winter lifts natural gas". The same seed always plays the same world, and plain historical games keep the smooth path. Pig iron in Texas no longer flips up and down every few weeks: the small weekly noise the old variance mode added to every world price is gone.
- Ports are no longer bottomless. When the corridor leans hard on imports the last shipments cost more and home prices rise toward them, and when it floods the ports with exports the last shipments sell cheap and home prices fall. Every firm exporting through the same port in a week is paid the same average price. Ports grow and shrink slowly with use, and plants change their output a third as fast as before, so a new plant's glut or a closed plant's shortage lasts months instead of weeks.
- Services read how much of their capacity sold and how many households in their own regions went without, so a region short of a service pays a little more and an overbuilt one pays less. With supply and demand in the same range, services may charge up to 30 percent over their usual price when households go without (was 10 percent) and stores and other sellers with no import to compete with up to 50 percent (was 30), so a region short of clinics or phone lines pays visibly more and a new plant brings the price down.
- Shops and services price on their street. A shop's or service's price rises when the households around it go without more than they did at the start, and falls when it has empty shelves or idle staff while a rival nearby has room too. A seller alone in its town with spare capacity holds its price instead of cutting it.
- The Markets screen data can say in plain words why a good's price moved this quarter, such as a shortage with imports past the ports' normal room, a glut, buyers short of inputs, new plants or the world price. The market rules are part of the game data's fingerprint; older saves still load.

**Warnings and letters**

- A tender offer for shares of your own company that would cost you control now says so on the card. When accepting would leave you without a majority of the votes, refusing is the first choice, and the tender choice states what you would hold afterwards ("You would hold 49.99 percent and lose control of your company") and how far the bid is above or below fair value. Other tender offers are unchanged.

**The phone, tablet and Mac app**

- The iPhone, iPad and Mac app now plays the 2.0 game on its existing screens (the dense 2.0 layout for iPad and Mac comes later). The new-game screen has "At the helm" (the three offered companies with their rank, sector, value, a year's sales, plants, workers, the price of control and your fortune, saying so when the fortune was scaled up to pay for control), an ambition with its bronze, silver and gold in plain words, and a career length of 5, 10 or 20 years; leaving everything alone starts the game as before. The CEO office has a Career section (ambition, medal, rank, what the next medal needs and the board's warning), and when a career ends a full screen shows the medal, the verdict, the year by year record, the moments that mattered and three ways on: start a new career, keep playing in this world, or the main menu. Raids shows campaigns against you, by you and between rivals with the weeks left, the chance and a Defend button; Plants on offer shows break-up auctions and rivals' listings with the engine's figures, a sealed bid, listing one of your plants and accepting or withdrawing; Where a new plant would pay lists the openings with Build here. The Actions screen can also bid for, list, accept, withdraw and fold in a company, and a good's page says in one sentence why its price is moving.

**The map**

- Running oil, power, chemical and heavy industry plants give off crisp pixel smoke that rises from their chimneys and leans downwind. A plant that is running hard smokes more, a plant that is mothballed does not smoke at all, and the smoke fades by shrinking, never by blurring. At night the tops of tall towers and chimneys blink red, and tower beacons are red.
- Construction sites show how far the build has got: a foundation first, then a steel frame going up floor by floor, then walls rising up the frame, with a tower crane whose arm turns slowly. A new plant grows up out of the ground over about a second instead of popping in.
- Freight runs where your freight lanes run. Trucks follow the roads, trains the railways and barges the rivers between the two regions of a lane, and ships cross the lakes and the sea between coastal harbours. A busier lane gets more vehicles, and vehicles keep a minimum size on screen so they stay visible when you zoom out. Without any lanes the map falls back to trucks running along the roads between your plants and the nearest city, trains on the railways and ships from coastal plants.
- Vehicles are proper models. A truck has a cab and a trailer that matches what it carries: a round tank for fuel and chemicals, an open deck with steel plates or logs for steel and timber, a closed box for goods and a hopper with a heap for grain and ore. A train is a locomotive with four to eight wagons of the matching kind. Ships come as bulk carriers, tankers, container ships and, on rivers, barges pushed by a tug.
- Coastal and river port cities have a harbour: a paved quay with stacks of containers behind it and gantry cranes whose trolleys run out to the ship and back. Ships come in, lie at the quay for a while and sail again.
- The countryside has real trees, farms and houses standing on it when you zoom in close (about 60 km across or less). Forests are full of trees: pines and firs in the north and up in the mountains, broadleaf trees further south, with their leaves turning red and gold in autumn, bare branches in winter and snow on the branches when it snows. Fields have lone trees along their edges, beside roads and rivers, and farmsteads with a red barn, silos, a farmhouse and a row of trees. Round the cities, suburban houses stand on the blocks, and a region people are moving into fills with more houses while a region they are leaving thins out. Nothing stands on water, roads, rails or inside a plant's grounds, every tree and house is in the same fixed place every time you look, and trees and houses cast the same hard shadows as the buildings. Zooming out thins them out step by step instead of fading them.
- The map at night has a living city. Lit windows and street lamps are scattered over every city by district: plenty in the centre, fewer in the suburbs and hardly any in factory districts. Roads and motorways carry a line of lamps close up, and from far away the big cities show as small clusters of lights. Every light is a single flat pixel in the game's own colours, with no glow. A few windows in lit buildings flip on or off now and then. Trucks and trains show white lights at the front and red at the back after dark, and ships carry a mast light with a red and a green light at the bow.
- Clouds drift slowly across the map with the wind, taking their shadows with them, and never run out or jump, however long you leave the map open. Water moves: the little wave marks on the sea and on lakes shift along in whole steps, quicker at sea and slower on a lake, while rivers stay calm.
- Point at a plant and it gets a thin bright outline, gold for your own plants and white for a rival's. The plant whose report is open gets a pulsing outline that steps between two colours and between one and two pixels wide.
- While the map is showing and "Animations" is on in Settings under Graphics, the map redraws every refresh of your display when something is moving at the zoom you are at. It rests when you leave the map or turn animations off, and it keeps moving while the game is paused. With animations off the map is a still picture: no smoke, vehicles or blinking lights (construction stages and grown buildings still show).

### Changed

- Weeks run faster again, with exactly the same results. Rivals that build, close and pay out had made a simulated week cost about 1.6 times what it did, and this second speed pass trims the engine's per-good searches (shortfalls, room to build, input cover, the goods exchange's pairing of buyers and sellers). Every saved game and every test world plays out week for week as before.
- Texas is a climb you can make. Its rival companies open at 70 percent of their old size: the oil patch carried half as much capacity again as the Great Lakes for the same number of workers and households, so a new company had almost no room to sell into. The same firms, industries and oil bust are all there. Over ten years a careful founder now about doubles its money in a typical Texas career where it used to lose a fifth, and finishes in the top half of the league in four careers of ten (was two); a company left idle still ends in the bottom half. The figure is part of the game data's fingerprint for Texas only; Texas saves from before still load, and the other scenarios are unchanged.
- Weeks run faster in the bigger world. The rivals look up the room to build, the plants already in a region and the corridor's spare inputs from shared tables instead of copying them for every candidate, and each company's books check their own order only for what was posted since last week. Looking up each week's room once instead of per candidate made a ten-year Texas career about a third faster, and the shared tables cut roughly another 15 percent. Nothing in the game changes: every result, save and hash is identical.
- Buildings on the map look much better. Every sector's plant has more to it: power stations have cooling towers, stacks and pylons, chemical works have fenced tank farms, factories have loading docks with trucks, mines and oil fields have pumpjacks, farms have furrowed fields, barns and silos, warehouses have yards full of trailers and containers, and offices, hospitals and flats have rows of windows. Roofs show vents, skylights and air conditioners, and doors and parked vehicles show how big a building really is. Window rows are dark by day and light up at night. A building is still the same size on the ground at every zoom.
- Your rivals' buildings carry their company's colour on the roofs and trim, so you can tell whose plant is whose at a glance. Your own plants keep the gold roofs. A plant you have mothballed turns grey and its windows go dark.
- City centres grow with the city. The biggest cities have tall skylines with stepped towers and crowns, mid size cities have a handful of mid rise blocks, and small cities have low buildings; the further from the centre, the lower it gets. Cities down to a quarter of a million people have a small downtown. Plants are never put down inside a city's skyline; they stand beside it.
- Cities no longer read as one repeating grid. Downtown is a tight, bright block grid, the inner city has medium blocks with the odd park, outer suburbs have larger blocks with lawns, scattered trees and green patches, and industrial and harbour districts have big grey lots. Streets run unbroken across the map but the gaps between them differ block to block, so no pattern repeats at city scale.
- Major rivers are drawn as water ribbons that get wider as you zoom in, with a lighter bank edge. The Rhine, the Ohio, the Mississippi and the other rivers of the map data show on every scenario. Roads and railways that cross a river or a narrow strait get a bridge deck with dark edges, and close up, interstates and main roads are wider with a darker kerb and a light edge line.
- Map ground is finer and clearer up close. Forests are canopy clumps with a hard shadow, cities are street grids with avenues and lighter and darker blocks, farmland has crop rows that run one way per field, and desert and scrub carry a sparse scatter of brush and sand. Tiles are mirrored and turned block by block so patterns no longer repeat over a few kilometres. Fields change with the season: pale young crops and dark ploughed ground in spring, ripe gold fields and dense dark crops in summer, ripe and ploughed in autumn. Lakes and coasts get a lighter shallow band along the shore with a clean stepped edge, and open water has a sparser, less regular scatter of wave marks.
- Far away, the dark outline round small buildings no longer swamps them into a black blot, and the ground texture step while zooming no longer flips back and forth when the camera hovers at a boundary.

### Fixed

- The raid sheet on iPhone, iPad and Mac no longer shows an old raid's result as the result of the one you just launched. Raids are announced four weeks ahead, so it now says the campaign is announced, when it is decided and the chance today; a refused second raid or a refused give-up reads in plain words, and the out-of-date line about raiding once every thirteen weeks is gone.
- A new power station, phone exchange or other service business runs at what its buyers want. A new service plant used to cut its own output in its first weeks, while it was still waiting for fuel and had sold nothing, and then could never climb back: it aimed at what it had sold plus a tenth, and with sales counted in whole lots a small plant lost exactly that tenth to rounding. A new gas power station sat at half its output for good and earned a third of what the sector board promised. Now a service plant that made nothing waits, and one whose buyers took everything it made runs up. A new gas station sells all ten lots a week and earns what the board said.
- Rival companies build shops and services where households go without. The room-to-build signal took off any capacity the sellers already there were not using, but counted plants that could not run for lack of staff as spare, so households waiting on an understaffed phone exchange or care home looked like households with no money. Only capacity a seller can actually run now counts. Unmet household demand falls over a decade in Texas, Silicon Valley and the Ruhr, and household prices move more.
- Power stations no longer go broke for no reason, and plants no longer sit without electricity while generators elsewhere have power to spare. Electricity used to be shared only inside a single county: a factory in a county with no power station got none at all, and a power station was paid by only one of its customers each week while the rest of the bill vanished, so most stations closed within two years and the corridor made a third of the power its plants needed. Now every plant draws from the grid of its whole country or currency area, a short grid is shared fairly (every plant gets the same share of what it asked for, new or old), power stations are paid for every unit they deliver, and when the grid runs short buyers pay more, imported power costs the import price, and companies build new power stations where the grid is short. Services that businesses buy (power, maintenance, research, software) get dearer when their business customers go short, not only when households do. The sector board no longer praises a new software studio, network or shop where the businesses already there have idle capacity, and it counts the electricity a new plant could actually get.
- Prices of goods the corridor exports no longer wobble up and down week after week. Home sellers used to read only what the very last exported lot fetched, which jumped a whole step whenever a week's leftover exports crossed a port's normal room; they now read what exporters were actually paid on average, which moves smoothly. Fuel in Silicon Valley reversed eleven times a year and now holds a steady course.
- Opening the weekly brief while the board had a mandate offer on the table could crash the game when one of the offered mandates was a cash cover goal. The brief now measures each offer against the chapter it belongs to, and the progress sum can no longer fail.
- Company alerts no longer show raw text such as "alert.decision" in the overview: decisions, past due payments, frozen payouts, incidents, law changes and plants up for sale or auction read as sentences, and an alert the game has no wording for shows what it is about instead of its internal name.
- The tables no longer drop their name column when the other columns need the room: the name stays pinned on the left, the other columns scroll sideways together when they do not fit, and no column heading is ever cut off. The league table leads with the company name (your own in gold) after its rank and sector badge. Figures that do not apply (a division's usual stock cover, regions served when it ships anywhere) read as a dash instead of a zero.
- The alert rail shows only raids and rival moves from the last 13 weeks, with the moves that involve your company first, and the company overview sizes its tables to their rows so a small company has no empty panes.
- Old saves are proven to open. Saved games written by 1.9.0, by the 1.10 previews and by each stage of the 2.0 previews load, play a year and save again in every scenario they were written for, and a save with no career stays a sandbox.

### Developer tooling

- The iPhone release job may run for up to two and a half hours: it ran out of time twice while testing and uploading to TestFlight.
- `cw-cli arc` plays ten-year sandbox careers across seeds with a chosen play style and measures whether the game is a contest: the player's rank and net worth each year, how often first place changes hands, firms entering and leaving, firms sitting at zero cash and zero workers, how far prices move against their reference, deals, attacks aimed at the player, how much the player changed the world compared with doing nothing, and speed. It prints pass or fail against the starting targets in `tools/arc_gates.json` (report only) and plays the real Texas, Silicon Valley and Ruhr and Rhine scenarios as the apps start them. Career gates name the ambition they judge.
- Play styles for `arc`: `passive` (founds one company, sets production once, never acts again), `reckless` (borrows everything allowed and overbuilds), `noise` (one shifted random draw and nothing else, so the "firms ended differently" figure has a floor; `--noise-json` reports influence net of that floor) and `steward`, for careers started at the helm of an established company (it keeps the plants that earn, mothballs the newest plant of a division that lost money over half a year and lists it for sale after another half year, invests spare cash in up to three new plants at a time sized to the room the market shows, bids for plants on offer, defends raids and keeps control).
- The `skilled` style (and `skilled-organic`, the same without buying other companies) plays as a careful human could with the commands a player has. It founds the scenario's company with all the spare cash, builds up to three new plants at a time from its own cash, each of a different kind and place and judged on its own, and builds only after the company has traded a quarter at a profit and the last plant earned at least 40 percent of what the engine's opening signal promised. It discounts that signal by how its own past plants did, never rebuilds a good or place that failed, and judges a new plant only after its ramp-up (half a year). It keeps 26 weeks of fixed costs in cash after every build, borrows only the shortfall for an approved build and only against proven earnings, mothballs the newest plant of a division that lost money for a quarter, reopens a plant it closed when its opening pays again, runs marketing as a defence against raids (doubling it for a quarter after one), applies the CFO's fixes and refuses tender offers. It bids for a plant on offer when its opening figures repay the price inside its payback limit and reopens a mothballed plant it wins (`--no-plant-bids` turns bidding off for comparison).
- The reference players no longer sell control on a tender card (the `acquirer` and `expander` styles answered every card with its first button, which was the sale); `--legacy-cards` keeps the old behaviour for comparison.
- New measures in `arc`: rank and net worth for careers; plants in the world at the start and end of each year; rival plants built, closed and gone, cash paid out, the change in the ten largest rivals' capacity and the share of household demand for services and shops that went without; price range split into traded goods and local goods (households buy a local good: gated at a median yearly price range of at least 8 percent) and business services (reported, no gate); plants sold at auction and by listing, the share of a failed company's plants that found a buyer, what auctions fetched against the scrap rate and how often the player could have bought; plants sold, plants written off and what the old rule would have paid; mergers a decade and firms another firm came to hold at ninety percent or more; raids on the player by companies that had bought a plant in the same region or folded in a company; rival plants reopened after being mothballed; and a business-inputs line, the share of their plan (within their staff) that plants which buy inputs actually made, gated at 80 percent or more in every year from year 3. New gates ask for at least one plant changing hands a decade for every ten companies and a merger in most careers. A per-career log lists hostile moves aimed at the player (who, when, what, how it ended), with counts of firms whose controlling owner changed and a split of dissolved firms into insolvent and voluntary.
- `cw-cli market-trace` prints a week by week table of every good's price beside its stock, output, imports and exports, and what businesses went without of each service. `--markets-json` tries other market rules. `cw-cli openings` prints the room-to-build signal. `cw-cli story` prints one career week by week from the engine's own figures (cash, debt, each plant's real profit against the sheet). `cw-cli helm` reports where the firms ranked 10 to 15 at the start end up when left to the rival AI. `cw-cli opps` and `cw-cli probe` scan every sector and region by the sector sheet and by playing a lone plant for 70 weeks.
- A fast part of the two-year entry test runs with the normal tests: the top new power station in Great Lakes and Silicon Valley must sell 60 to 140 percent of its promise a year after opening. The full test, `entry_two_years`, follows entrants into each sector class for two years against what the board promised, gives its entrant marketing at four percent of promised sales and reports a plant a rival raids away instead of judging it.
- Saves from 1.9.0 (all four scenarios), a 1.10 preview and each stage of the 2.0 previews are kept as test fixtures in `crates/cw-session/tests/fixtures`, each written by the real build of that release, with tests that load, play 52 weeks and save again. The 2.0 release checklist in `docs/RELEASING.md` is rewritten for the cut.

## [1.9.0] - 2026-10-31

### Added

- On Windows, the new map now draws straight to the screen inside the game window, once for every refresh of your display, for exactly the view you are looking at. Dragging, zooming out and turning no longer warp an old picture, so buildings stay put instead of swimming and zooming out never shows bare edges while a new picture loads. Names, badges, buttons and panels still draw over the map. If your machine cannot do this, the map keeps working the way it did before. If the direct map ever stalls (no picture within two seconds of opening, ten slow frames in a row, or a map window that stays blank), the game switches to the copied map by itself for the rest of the session and says so in the frame counter. Settings, under Graphics, has a new choice, "Draw the new map": Direct (fastest) or Copied (compatible). It starts on Direct on Windows with Direct3D and on Copied everywhere else.
- Escape on desktop opens a game menu that pauses time: Resume, Save, Settings, Save and return to main menu, and Save and quit. Escape also closes Settings and other open screens. The sidebar keeps Save, Settings, Game menu and Main menu in view on a short window, and its pages scroll.
- A rival that is the target of a takeover now gets help from friends. Once a raider's stake in a
  rival company is public (5 percent of the votes), one friendly rival with cash to spare steps in: it
  makes the company a friendly offer above the market if it can fund one, or otherwise buys a
  blocking stake on the exchange a little at a time. Friends are firms in the same group or allies
  with no grudge and no closer tie to the raider. It never defends your own company for you.
- Houses on the map now follow where people move. Zoomed in, a region that people are moving into
  shows more houses round its cities and a region they are leaving shows fewer, on top of the boom and
  recession look. Every house stays at the same spot on the ground at the same size; only how many of
  the possible houses are built changes, so nothing slides or jumps as you move the map.
- Buying and selling shares now happens at once, straight from the public float, like Capitalism Lab.
  Press Buy now and the shares are yours, bought from the investors who actually hold them. The price
  climbs as you buy (and falls as you sell), and you pay the average along the way. You can buy
  everything the public holds if you can pay for it. A price limit is optional: set one and the
  buying stops where the price would pass it. The buy and sell dialogs show a live quote as you
  type (shares, average price, total, where the price ends and how much of the company you would
  own), with a Max button. Rivals trade the same way, so their takeover plans now buy at once in
  small steps.
- On the desktop the map can sit beside any page. Press Ctrl M or use "Dock map" in the sidebar and the
  page you are on gets the map on its left, with a handle between them to drag (or use the arrow keys
  on it). Each page remembers its own width and whether it is docked. Pages that need room scroll
  sideways instead of squeezing.
- Hover any figure in the status bar, the CEO Office, Financials, Markets and Stats and a short note says
  what it is and how it is worked out, in plain words. The brief's lines and your CFO's reasons explain
  themselves in the same way.
- The chief executive you chose now shows up everywhere: letters to your company greet them by name,
  your company page shows their face and temperament, and the paper shows who runs the company beside
  any story about it.
- A Linux AppImage is built beside the .deb from the same release image, with a desktop entry and the
  game icon. The Mac download is now a disk image with the game's artwork and an arrow to drag the app
  to Applications (still unsigned).
- Screen readers: every icon-only button and every chart now has a spoken description, and charts say
  their last value and which way they are heading.
- The new map now also runs on iPhone, iPad and Mac, as an opt-in preview. Turn on "New map (preview)"
  under Graphics in Settings and the map is drawn by the device's graphics chip: stylized terrain,
  roads, rails and buildings that keep one size on the ground however far you zoom. Names, division
  badges and taps use the picture on screen, so nothing slides while you move the map. The globe, the
  Freight view and any device that cannot run it keep the current map. It is off by default. With
  "Show frame rate" on, a line in the corner says what is drawing the map and how long a frame takes.
- Rivals can now plan a takeover over several quarters. A rival with a raider, financier or
  integrator for a chief picks a company that trades under what it is worth, buys its shares on the
  exchange a little each week (never more than half of what the market can fill, and never at more
  than 2 percent over the price), and tells the world when it passes 5 percent: a story in the paper and
  a letter to you if it is your company. If the price runs away, the campaign drags on past a year and a
  half, the rival's cash runs short or someone else takes control, it gives up and sells. Otherwise,
  at a quarter of the votes, it launches an ordinary takeover bid. You can answer with the tools you
  already have: buy back shares, find a friendly buyer, issue shares, or raise guidance so the price
  runs past the rival's limit. There is no poison pill yet. Rival dossiers say what the rival is likely
  to do next, from its public stake and open bids only. The company page and the dossier of the target list
  every stake of 5 percent or more with a small line of how it grew, and the weekly brief warns you when a
  stake in your company grows.
- Workers move between regions for pay and jobs, a few percent a year at most, less with distance
  and across state lines, and their households and their spending move with them, so demand follows
  the work. Region dossiers show how many workers moved in or out over the year and week by week.
- Rivals can now plan a takeover over several quarters. A rival with a raider, financier or
  integrator for a chief picks a company that trades under what it is worth, buys its shares on the
  exchange a little each week (never more than half of what the market can fill, and never at more
  than 2 percent over the price), and tells the world when it passes 5 percent: a story in the paper and
  a letter to you if it is your company. If the price runs away, the campaign drags on past a year and a
  half, the rival's cash runs short or someone else takes control, it gives up and sells. Otherwise,
  at a quarter of the votes, it launches an ordinary takeover bid. You can answer with the tools you
  already have: buy back shares, find a friendly buyer, issue shares, or raise guidance so the price
  runs past the rival's limit. There is no poison pill yet. Rival dossiers say what the rival is likely
  to do next, from its public stake and open bids only. The company page and the dossier of the target list
  every stake of 5 percent or more with a small line of how it grew, and the weekly brief warns you when a
  stake in your company grows.
- Workers move between regions for pay and jobs, a few percent a year at most, less with distance
  and across state lines, and their households and their spending move with them, so demand follows
  the work. Region dossiers show how many workers moved in or out over the year and week by week.
- Pick your own chief executive when you start a game: one of six faces from the portrait kit, one
  for each temperament, a name of your own if you like, and a line on how that temperament runs a
  company. They sit behind the desk in the CEO Office, in place of a borrowed face, and are saved with
  your career.
- The CEO Office is now a room you can walk around. At the top of the screen is a pixel-art boardroom
  with the things that matter standing on the furniture. Your chief executive sits behind the desk,
  smiling when the quarter made money and frowning when it lost it, with a name plate. The window
  shows the map around your headquarters. A wall chart shows this quarter's profit with a small
  line, the phone blinks red when letters are waiting, and the newspaper on the side table shows
  today's headline. The board sits behind its table with the goal it set you standing on a card,
  three chairs hold your executives (or an empty chair that says Hire), the safe shows your cash,
  the trophy shelf fills as you earn achievements, the weekly brief is a memo on the desk, and a
  door leads to Research. Tap any of them to open the screen it belongs to. Hover over an object, or
  press and hold it on a phone or tablet, to see what it is called. Screen readers read out every
  object with its figure. If you have Reduce Motion on, the phone's light stays on instead of
  blinking. Everything the CEO Office showed before is still there, below the room on a phone and
  to the right of it on a computer.
- Elections with faces, campaign money, state laws and public tenders. Every state now has a
  governor race, and the country has a leader race, each between two named people with a portrait
  and two or three promises (right to work, corporate tax, environmental rules, and for the country
  common carrier and merger review). A weekly poll follows the economy in that state (jobs, wages
  and prices) and campaign money. The winner's promises become that state's laws thirteen weeks after
  the vote. States now differ: right to work slows unions down, a state corporate tax adjustment is
  added to the national rate for companies headquartered there, and stricter or lighter environmental
  rules change what heavy industry pays and waits to build. You can give to a candidate from the
  company's cash in the last six months before a vote, up to a cap the state's law sets (default
  $250,000 per company per race). The gift is printed in the paper the next week with your name,
  adds a bounded few points to that candidate's poll, costs a little standing with the other side
  and earns some favour if your candidate wins. Rivals give too, by temperament and by which laws
  help them. The state also puts roads, power lines and port expansions out to tender: companies,
  rivals included, bid a price and a delivery time, the best bid wins, builds it (paying
  contractors and buying steel in the region) and is paid in four stages from the state's budget,
  less for finishing late. When it is finished the region really changes: more truck or sea lane
  capacity, more port room or a stronger power grid. The paper reports polls, debates, gifts, results,
  tender openings and awards, governors write to companies with big plants in their state, and the
  weekly brief lists tenders you can bid on and elections near your plants. In the app the Economy
  tab has a Politics section with the races, candidate cards, a Give button showing the cap and the
  disclosure warning, the poll chart, the laws in force and coming, and tenders with a bid form that
  quotes your cost and profit. Saves from before this load fine; the races are drawn the next week.
- A new map for the Windows and Linux game, as an opt-in preview. In Settings, under Graphics, turn
  on "New map (preview)" (it starts Off). The map is then drawn on your graphics card in the new
  stylized look: terrain, lakes, roads, rails, cities, and your plants and your rivals' plants as
  buildings, with day and night and clouds following your settings. Clicking a region still opens
  its board, map modes still tint the regions, and names, badges and the legend are the same as
  before. While you drag or zoom the picture is drawn at a lower detail and sharpens when you stop,
  so it stays smooth. The frame counter shows what it costs, for example "map: GPU (your card),
  3.1 ms render, 2.4 ms copy". If the computer has no usable graphics card, or anything goes wrong,
  the game quietly keeps the current map and the counter says "map: classic, no GPU". The globe and
  the Freight map mode always use the current map. Texas, Silicon Valley and Ruhr and Rhine now
  have terrain and city outlines for it, as Great Lakes already did. Testers: this is a preview for
  finding performance problems on real machines, please send the frame counter line with any report.
  Buildings keep one true size at every zoom (they no longer shrink as you zoom in), and names and
  badges are placed for exactly the view the picture shows, so nothing slides while you move.
- The 1.9 cast. The game now has forty named people instead of twelve, ten for each scenario, and
  every one has a face. Each scenario has its own union leader, newspaper journalist and market
  analyst, and the rest are chiefs, governors, party leaders and central bank chairs as before. The
  paper puts the scenario's journalist's name and face on its stories, union letters come from the
  union leader, and analyst notes come from the analyst. Each scenario also has two named people for
  hire (a chief financial officer, chief operating officer or logistics chief) who are always in the
  first pool of candidates, with a one line note on what they are good at. Faces show a mood: a rival
  looks pleased in a letter about a deal or after beating off a raid, displeased after losing plants
  to you or when workers walk out, and neutral otherwise; the journalist looks displeased on stories
  about raids, failures and unpaid bills; and a rival's page follows how its latest raid went.
  Portraits are 32 pixel busts with three moods in letters, the paper and company pages, 16 pixel
  busts in lists, and a 64 pixel office portrait for the named chiefs on company pages. Every
  generated chief executive has a face drawn from their own name and age, so a name never sits on an
  obviously wrong face, and none shares a first or last name with a named person. Moustaches, long
  hair and one stray stripe on a smiling face were redrawn. Saves from earlier previews still load:
  the people are content, not part of a save, and the first twelve keep their places.
- Earnings season. Every listed company now reports each quarter. At the start of the quarter an
  analyst writes an estimate of its operating profit from its trend, its sector and a little
  luck, so estimates can miss. On results day the share price moves on the surprise: a beat lifts
  it, a miss drops it, bigger surprises and repeated surprises move it more, and no move is ever
  more than 12 percent. Prices move and nothing else: no money is created or lost. Each listed
  company has an analyst rating (buy, hold or sell) from its value against its price. Company
  pages show the estimate, the last results against it, the rating and when it reports, and the
  stock board marks companies reporting this week. The weekly brief lists "Results in 5 weeks:
  analysts expect $X" under what is due, the paper runs the biggest surprises, and the analyst
  writes to you before and after your own results.
- Guidance. On your company's page, Give guidance tells the analysts a range for the quarter's
  operating profit and explains the risk first. They move their estimate toward the middle of the
  range. Meet the low end and the market trusts your numbers more, so a later miss moves the
  price less. Miss it and the company loses reputation and trust, and a second miss in a row (or a
  deep one) brings activist investors. A low end well under what the analysts expect is seen as sandbagging and earns no trust.
  Rival companies give guidance too, with the same rules.
- Short campaigns. A company whose price runs to twice what it is worth, yours included, can
  now draw an activist campaign against it, which knocks a few percent off the price when it
  opens and then runs like any other activist campaign.
- Developer: the stylized map renderer (`cw-render`, not yet in the apps) now draws the real interstates, main roads and railways from the 1.8 map data (interstates are the only prominent roads: grey asphalt with a darker edge and a gold dashed centre line only at the closest zoom; main roads appear only at the closest zoom as a faint line one step off the ground colour; thin light rails with sleepers only at the closest zoom; widths in whole screen pixels, laid on the terrace heights with short ramps at walls; each zoom band simplifies and merges near-parallel roads, builds its own tiles and draws only the tiles in view), a light pixel texture per ground type that fades out as the camera pulls back (forest canopy, field rows only north-south or east-west on half the fields, no diagonals, and gold holdings let the land show through), real city footprints from Natural Earth urban areas with street grids and small downtown blocks, world-space wave dashes, a highlight on terrace wall tops, and the 1.8 cloud levels (off, thin, light, heavy; default light, thinner than before, with an outline, underside band and ground shadow, and none at the closest zoom). Six draw calls. New bake tool `tools/render_bake_urban.py`.
- Executives. Every company can hire a chief financial officer, a chief operating officer and a
  logistics chief, and your rivals do too. Each is a named person with a portrait, a level from 1 to
  5 and a temperament, and each changes one real number. A chief financial officer takes up to
  0.75 points off the interest on loans and bonds and adds a little interest on idle cash. A chief
  operating officer cuts the time to build by up to a fifth and lets a full plant run a few percent
  above its rating. A logistics chief takes up to a quarter off what outside carriers charge above
  the owners' rate, and a little off lane reservations. Pay grows with level and company size, a
  contract runs two years, and a dismissal costs severance. In the CEO Office, the new Executives
  section shows each post, the person, what they change in plain words with the number, their pay
  and the time left, with Hire (a candidate list showing what each would do at your company, the cost
  and how soon it pays back) and Dismiss (with the severance quoted first). A rival's page lists its
  executives and what it would take to tempt one away. You can offer a rival's executive more pay;
  a speculator takes a small raise, a cautious person wants a lot. Rivals hire only when the saving
  pays for the pay, and some will try to poach yours. New hires introduce themselves by letter in
  their own voice, a poached executive's old boss writes, and hires and departures make the paper.
  The weekly brief suggests a hire when it would pay for itself inside two years. After two missed
  board goals in a row the board now names a new chief executive for your company, with a letter from
  the chair, and the count of misses starts again. Saves written before this load as they were and
  draw the pool of people on the next week.

- The weekly brief. At the top of the CEO Office, one panel says what changed this week (up to
  three facts, biggest first: profit and cash, a price move on a good you sell, a rival raid on
  you, a world event, a met board goal), what is due (decisions, the board's goal offer, loan
  payments, takeover bids, with weeks left) and up to three suggested moves. Each move comes with
  the game's own figures: build more where imports are filling demand you do not meet, with its
  cost and payback; reserve a freight lane where outside carriers take a lot of your money; cut
  or raise a price where stock piles up or sells out; match output to demand; pick a board goal;
  raid a rival when the odds are good and you can afford it from what you earned. Review opens
  the usual dialog already filled in, and nothing is sent until you confirm there. The panel
  folds away and remembers it. On desktop, a new setting, Show the brief each week, opens it
  when a week starts while time is paused or at normal speed. It is never read at faster speeds
  more than once a week.
- The weekly brief never goes quiet when the company is losing money. If the last four weeks
  add up to a loss, the CFO's reasons lead the moves, biggest weekly cost first, each with its
  one-button fix and how much it saves a week. With no single reason, the brief says where the
  money goes ("Wages are 62 percent of revenue") and opens the weakest division. "Hold your
  course" now comes only with a reason, such as how profit moved. Builds are judged on the
  division's margin at today's prices up to ten years, shown in years, and rank last unless they
  pay back inside three years. On Apple, Review opens the game's own build, raid, lane, pricing,
  board offer and division sheets, and the brief has a snapshot test.
- Letters from the people in your world. The Inbox is now correspondence. A rival chief writes
  after a raid on you or by you, and after a joint venture or a friendly deal. A bidder writes
  when they bid for your company. The central bank chair writes after a rate decision and gives
  the bank's reason. Your governor or the leader of the government writes about new laws and
  election results. The union writes when your workers strike. Your chief financial officer
  sends a memo when the company is losing money, with the biggest reasons, and a short one on a
  strong quarter. An analyst writes when the game sees a big event coming, such as a bank
  failure. Each decision that used to be a card now arrives as a letter from the office that
  brings it, a bank, an insurer, a regulator or the union, with the same answer buttons and the
  same due week. Every letter has a portrait, the writer's name, role and company, and is
  written in their voice: a raider is blunt, a cautious chief is careful, a financier talks in
  figures. Letters only state facts the game recorded and stay short. Decisions are pinned on
  top, unread letters have a dot and the Inbox badge counts them, opening a letter marks it
  read, and letters older than eight weeks move to an Older letters list. Rival moves that
  involve nobody writing to you stay in a small list below the letters. Which letters you have
  read is saved with the game, and older saves simply show every letter as unread.
- The weekly paper. Every week the game prints a newspaper for your scenario (The Corridor
  Times, The Gulf Ledger, The Valley Wire or Rhein-Ruhr Kurier) with a lead story, up to three
  briefs, a markets column and a classified strip. Stories are only things that really happened
  in the last four weeks: raids, takeover bids, strikes, rate decisions, elections and new laws,
  incidents, scenario events, early warnings of what is coming, and your own quarterly results.
  Anything you are involved in comes first. Tap a story to open the company, market, region or
  deal it is about, and use the back issues buttons to read earlier weeks. A one line news
  ticker under the top bar on every screen shows the top headline and cycles through the top
  three while time runs (it holds still when time is paused or animations are off). On desktop
  the paper is in the sidebar under World (F8); on phones, open it from the ticker or the Inbox.
  Several bids for one company read as one story, dates read like "week 21, 1982", and the
  ticker stays quiet at 2x and 4x speed.
- Chapters and board mandates. Each year of a career is now a chapter with a name (for example
  "Chapter 3: The Squeeze" when a historical event plays that year). At the start of each chapter the
  board of every company offers three goals, such as holding a bigger share of a market, lifting
  profit, making an input yourself, keeping cash in reserve, cutting debt, winning a raid or listing a
  subsidiary. You take one in the first four weeks. Meet it and the company pays you a management
  bonus and its standing improves. Miss it and the board loses confidence, and two misses in a row can
  draw an activist investor. Rival companies pick goals the same way. These replace the old quarterly
  board goals, so there is one set of goals now. On screen, the offer sits at the top of the CEO
  Office as three cards. Each says what the goal is, how it is measured, what meeting it pays (a
  management bonus and standing) and what missing it costs, with a Choose button and how many weeks you
  have to decide. It never stops the clock, and an offer you leave alone lapses with no penalty. The chair
  of the board also writes you a letter in the Inbox when the offer opens. Once you choose, the card
  becomes a goal strip with a progress bar, a number and a plain sentence on where you stand, plus the
  weeks left in the chapter. When a chapter closes, a short panel tells you once whether the goal was met
  and what it paid or cost.
- Twenty career achievements, such as your first raid won, a subsidiary listed, ten companies in your
  group, surviving a hostile bid, seeing a bank rescued, living through every event of a scenario and a
  thirty year career. Each is earned once and remembered with its week. The new Hall of Careers page
  (from the CEO Office, the desktop sidebar under You, or F9) lists this career's chapters in order
  with the goal you took and whether you met it, shows the achievements as 8-bit badges (locked ones
  are dim, with their name), and shows the five-year score when the career is scored. Every career
  you leave is kept as a short line (title, scenario, chapters, goals met and missed, achievements) in
  the Hall of Careers on the main menu.
- Scenario history. Each scenario now has dated events from its own period that play out in your
  career: a regional bank failure and the 1986 oil collapse in Texas, the technology bust and the
  2001 recession in the Great Lakes, a browser listing boom and the dot-com bust in Silicon
  Valley, the reunification boom and the 1992 currency crisis on the Ruhr and Rhine. Every event
  is announced a few weeks ahead, then changes prices, demand, lending costs, central bank
  mood or the law for a while. New games choose Historical (the default), Off or Shuffled, which
  keeps the same events but moves their dates by up to half a year. The new game screen has a
  Scenario history choice with a plain line on what each does, and the economy panel on the
  Markets screen has a History card listing announced events ("in about 4 weeks") and the ones
  that already happened, newest first. Tap a past event to read that week's paper.
- First-run setup on every platform. The first time you open the game it walks you through a few short
  steps: a welcome, a one-second graphics test that suggests Low, Medium or High for your device and shows
  a preview of each, which version track to follow (Windows, Linux and directly downloaded Android only),
  whether to share anonymous market data with the plain explanation, and whether to use the tutorial, with
  the folder your saves are kept in on a computer. Skip takes the defaults, and nothing is saved until you
  press Play or Skip. On Windows and Linux the test also tells you how the game is drawing and warns in plain
  words if it is in slow software mode. You can run it again from Settings with Set up again. If you are
  upgrading from 1.8, you see one What's new screen instead, with a button to run setup, and none of your
  settings change.
- The frame counter (Settings, Graphics, Show frame rate) now also shows how the game is drawing
  (Direct3D, OpenGL, Metal or Software) and the size of the map in pixels. Software drawing shows in
  amber, because it is far slower than a graphics card.
- Developer tooling: a new `cw-render` crate holds the first prototype of the 1.9 GPU map
  renderer. It draws the Great Lakes 2000 scenario offscreen with wgpu, in one fixed 48 colour
  palette, clean land cover patches (dither only across the border between two ground types),
  gently stepped terrace terrain from public elevation data that keeps the Midwest nearly flat
  and shows the Appalachian plateau, greedy meshed into a few thousand quads, flat water with
  a lighter shoreline and static wave dashes, gold player holdings over visible ground with one
  pixel borders, outlined voxel buildings at each region's anchor city on grey city footprints,
  region borders, a sun with hard shadows for
  terraces and voxel buildings, floating clouds with an outline, a ground shadow and less coverage as the camera zooms in, and a night
  palette with lit windows. Run `cargo run --release -p cw-render --example render_scene -- <out_dir>`
  to write the scenario, close and turned views and print frame times and draw counts; on a
  machine without a GPU it uses the Mesa software driver. `tools/render_bake.py` fetches the
  elevation and bakes the small heightmap. The crate is not linked into the game or the apps
  yet and changes nothing players see, no saves and no hashes.
- A proper Windows setup program, in the look of the game, replaces the plain installer screens.
  It has a welcome page with the game's art, the licence, a choice of folder, Start menu and
  desktop shortcuts, a progress page and a finish page with Play Corporate Warfare now. It
  installs just for you by default, with no administrator prompt, into your local programs
  folder, and offers all users instead. The same setup program installs any version over any
  other, newer or older, so changing version never needs an uninstall first, and it never touches
  your saved careers and settings. If the game is open, setup tells you to close it first.
- Uninstalling asks whether to keep your saved careers and settings. Keeping them is the default,
  the folder is shown with a button to open it so you can copy your saves, and they are only
  deleted if you choose that and confirm. A silent uninstall always keeps them.
- Setup removes a 1.8 Windows installer (MSI) copy of the game first and keeps your saves. Windows
  asks for permission once, because the old copy was installed for all users. A release can ship
  both files: the in-game updater and version list use the setup program when a release has one
  and the MSI when it does not.
- A rival's recent moves no longer list the same move twice in one week (for example "Started buying
  fuel for storage" for two plants).
- At 130 percent system font size on Android the bottom bar no longer breaks "Portfolio" across two lines.
- Public works contracts are now a fair fight and not a money tap. Rival bids sit near the real
  cost plus a normal margin of 8 to 11 percent (they used to add 10 to 22), every firm with a plant
  can bid, firms that keep their books in another currency can win in Europe, and the works run over
  the estimate by 0 to 8 percent that nobody sees until the bill, so the lowest bidder often finds
  the job cost more than it thought. The state pays as the work progresses, not in lumps a quarter.
  A contractor now clears about 2 to 3 percent on a job, not 12 to 15.
- The state treasury no longer piles up money for ever. It aims to hold thirteen weeks of its
  income. When it holds more it spends more, opens public works twice as often and takes less tax
  from wages (down to 8 percent from 20); when it holds less it cuts back, opens no new works and
  takes a little more (up to 22). A three-year treasury used to end at about thirteen times where
  it began; it now wanders between one and a quarter and five times, with deficits as well as surpluses.
- Share prices now open where they trade a quarter later. They used to open at about half of what
  the companies' earnings supported and double in the first year in every scenario, which made
  everything look like a bargain. The first-year rise is now near zero to ten percent.
- Rivals only give campaign money out of what they earned that quarter, so a gift no longer tips
  a firm into a losing quarter (the first-year losing share is back where it was before politics).
- The new map's far land, seams, deserts and mountains are cleaned up. The land beyond the playable
  area now uses the same land colours as the land you play on, in fine cells near the edge that
  grow coarser with distance, and ends in a clean horizon of land or sea instead of big blocky
  squares. The dark jagged wall where the detailed land met the far land is gone, because the two
  now meet at the same height. Flat desert country such as west Texas reads flat, with a few wide
  steps instead of dense stripes, while real escarpments like the Caprock stay as clean steps.
  Steep mountain fronts such as the Sierra are drawn lower so they look like mountains, not
  walls. Your own buildings read better on gold land: the gold ground no longer reaches the
  roof's gold, and each building has a dark outline.
- The new map (preview) looks right in more places. Buildings are now a true size, a plant one to
  three kilometres across and a downtown block about a kilometre, so they no longer swamp the cities;
  they stay put and stay the same size on the ground when you zoom. When a building would be only a
  speck on screen, a small badge marks its place instead (gold for yours, the sector colour for your
  rivals). Your own buildings have gold roofs. West Texas and northern Mexico are tan scrub and
  desert instead of snow and grey rock: snow now follows the calendar and the place, so it falls on
  northern winters (the Ruhr in January) and on high mountains such as the Sierra, never on hot
  lowlands. Names keep clear of buildings. The edge of the map is no longer a hard board edge with
  black beyond it: when you tilt the view the land and sea carry on to a clean horizon.
- The map no longer comes apart when you drag it. The ground, clouds, buildings, labels, traffic
  and effects used to be drawn at slightly different moments, so they slid against each other and
  popped into place a moment late. They now always show the same view and move together, a quick
  rougher picture follows your hand while you drag, and the sharp one arrives as soon as you let go.
  Buildings are now fixed objects: each division, rival plant and city stands on its own lot on
  the ground at a real size, so it stays put and keeps its size relative to the land as you zoom,
  tilt and turn. Far out, a building never shrinks below a small minimum and gives way to a badge.
- The outside world no longer runs out of money. It used to buy your exports and keep them on its
  books forever while its cash only fell: in Texas it dropped from $855 million to $360 million in
  four years, in Great Lakes from $463 million to $201 million in five, and once it was empty
  exports would have stopped. It now sells what it buys on to the rest of the world, a thirteenth of
  its stock a week, at what it paid. Over thirty years in every scenario its account stays level or
  grows, and it never limits what you can export.
- Carriers fit their lanes better. Rivals no longer all build a ship or a pipeline for the same
  busy lane in the same quarter, and a rival whose carrier is under a quarter full and who is losing
  money shuts it down (it opens again when the lane gets busy). You can do the same with Mothball.
- A restructuring now changes something. Companies in restructuring used to come back after a few
  weeks with the same plants and the same costs, took another 50 percent off their debt, and did it
  again, over and over (94 percent of firms leaving the market in a five year Ruhr run were these).
  Now a restructuring lasts its full year, plants that lose money are closed down, and a company
  with nothing worth keeping is wound up instead. The same applies to you.
- The Windows setup program's licence page now says that the game sends an anonymous market summary you can switch off, instead of saying it sends nothing.
- New careers on Windows, Linux and Android no longer stop with an engine error around week 5. The inbox asked for letters from a week before the career began, which the engine could not count back to. Found by the new Android emulator check.
- Each scenario now opens in the money conditions of its own time. Texas 1981 starts with
  inflation near 10 percent and interest rates near 16 percent, and both fall over the next
  years as the central bank holds firm. Ruhr and Rhine 1991 starts with the Bundesbank rate near
  7 percent and rising. Silicon Valley 1995 and Great Lakes 2000 open at their own rates too.
  Before, every scenario began at 3 percent inflation and a 6 percent rate. Wages, bond yields,
  loan quotes and the opening loans follow the new numbers, and the central bank can now go as
  high as 20 percent.
- Farms in Silicon Valley and Texas keep their margins. Their grain and fertilizer prices used
  to slide to about half their starting level while wages rose with inflation, so farm profits
  of 10 to 14 percent were gone by year five. The price paths for those goods now ease only a
  little against everything else. Farm margins stay around 10 percent through year five in both,
  and fewer firms lose money (Texas 23 to 20 percent, Silicon Valley 27 to 23 percent in year
  five).
- The Belgian defence firms in Ruhr and Rhine can sell. The state now buys defence goods and
  strategic reserves from firms in every currency of the scenario, paying in their own money at
  the day's exchange rate, not only from the main currency's firms.
- Amounts from one thousand to under ten thousand in the brief, letters and papers now show a
  comma ("$5,399", not "$5399").
- Big cities keep their names on the close map. A city of a million people or more now always shows its
  name while its buildings are on screen, even when your own plants crowd the usual spots: the name
  moves further out and a thin line ties it back to the city. Region names and smaller towns give way
  first, never a big city.
- Traffic on the close map is cheaper to draw. Cars, trucks, trains and ships are prepared once as
  small pictures for each direction they can face and then simply placed, so busy roads cost less at
  large window sizes. While the picture for a new camera angle is still being prepared, vehicles are
  drawn the old way, so nothing flickers.
- Ruhr and Rhine firms can make money. The scenario sells far more coal, steel, chemicals and cars
  than its own households and plants use, and the outside world that buys the rest only had the
  same fixed purse as every other scenario, so by year 3 it could no longer pay and exports fell
  by four fifths. Four in ten firms were losing money by year 5, and the same firms kept going
  bust and restructuring. The outside world's purse now scales with how much the scenario has
  to sell abroad (Great Lakes keeps its old purse), and about two in ten Ruhr and Rhine firms
  lose money in year 5, level with Great Lakes. Texas improves as well.
- Losses no longer creep up as a career goes on. Rival companies paid for raids out of cash they
  held, whatever the raid cost against what they earned, so a raid quarter turned a profitable
  company into a loss maker. A raid campaign now costs at most half of what the company earned in
  the last thirteen weeks. Rivals also stop all building for the same imports at once: a plant
  that is still being built, or opened in the last two months, counts against the room other
  rivals see.
- On iPhone and iPad at the fastest speed, the screen no longer freezes for up to a second when you
  switch tabs or open a division. The division sheet now draws only what is on screen and does not
  rebuild when nothing in it changed, and the map's building models are read in the background
  from launch, with the drawing set-up warmed behind the main menu, so the map's first view opens
  much faster. The division sheet now opens as a light page first and fills in its sections a
  moment later, and the pixel font, buttons and sliders are warmed behind the main menu, so the
  first time you open a division no longer catches.
- Roads on raised tiles now sit on the tile they cross instead of floating at one shared height.

### Changed

- Pull requests now build on Linux runners only. Windows and Mac packaging moved to a nightly run on main (only when main changed) and to manual runs; the Mac app build runs on pull requests that change the app or carry the "ci:apple" label. This keeps the shared build pool free for the live game.
- Desktop: a paused game no longer redraws the map sixty times a second. The map's clock now rests
  with the game, so a paused map costs nothing and a fan stays quiet; it starts again the moment you
  press play.
- Desktop: the CEO Office is much lighter. The window onto the map is painted once when the week turns
  instead of on every frame, so the room at rest went from about 200 ms of drawing per frame to about
  27 ms on the test machine's software drawing, and a new week lands in the Office in about a quarter
  of the time.
- Desktop: coming back to the map shows the last picture at once instead of stalling while it is
  redrawn, a new week no longer rebuilds the interstates, and the room's pixel art loads faster.
- Desktop: the launcher loads the engine, the world map and the icons at the same time, so the game
  reaches the main menu sooner, and the phone's regional market list is only read while it is open.
- iPhone and iPad start faster and stall less. The world map is read in the background while the
  app opens, so the main menu no longer waits for it (the globe fades in as soon as it is ready).
  Opening a career builds its map in the background too, and the CEO Office's room art and portraits
  are prepared behind the menu, so the first visit to the office does not freeze. With the new GPU
  map switched on, its scene is built as soon as the career opens, and the map tab keeps it between
  visits, so opening the map is immediate instead of a few seconds of waiting each time.
- On iPhone and iPad, screens now redraw only when something they actually show has changed. Before,
  any change anywhere in the game (a price tick, a new letter, the clock) made every open screen
  rebuild itself, which cost frames while time ran fast. This should make scrolling and fast-forward
  feel smoother.
- Android: the game starts and opens its first map faster. The app now ships a startup profile, so the
  phone prepares the game's code when it installs the app instead of working it out on first launch,
  and the world map and picture files are read in the background while the main menu comes up, so the
  map no longer stops to load them when a career opens.
- Tooling: the Android and desktop builds now share a dependency cache and retry a download that Maven Central or Google rate-limited, so a 403 from a repository no longer fails a build that would pass a minute later. The Apple build keeps its Rust dependencies between runs, which removes most of its longest step, and no longer builds the extra size-report engine on pull requests.
- Tooling: the first-map-draw timing test on iPhone warms up SwiftUI's own one-time startup on a blank canvas before measuring, so a cold test runner no longer fails a budget meant for the map's layers.
- Weeks play faster and saves are quicker. On a large map a week now takes roughly a fifth to a
  quarter less time, the rivals think through their moves with far fewer repeated lookups, and
  saving and loading a five-year career takes about half as long. Results are unchanged: the same
  start and seed still play out exactly the same.
- Tooling: every change to the Android app now starts the trimmed release build on an emulator in
  CI, launches it, watches the log for crashes, and plays five weeks of a Great Lakes career on it,
  so a trimming mistake fails the check and not a phone.
- A smaller Windows and Linux download. The desktop game now ships without a large icon library
  it never used and with the unused parts of the screen toolkit trimmed away, so the Linux
  package drops from about 109 MB to about 63 MB. The Windows setup program also squeezes its
  files harder. The game looks and plays the same, and it reaches the main menu in the same
  time as before.
- Smaller downloads and a quicker start. The Android download is much smaller because the app
  is now trimmed of code it never uses and the direct download carries only the phone version
  of the game engine (the Play Store bundle already delivered just the right one). The game
  engine files are about a third smaller on every platform, and the Windows and Linux apps
  carry a leaner Java runtime and remember what they loaded last time, so they open sooner
  after the first run. Nothing about the game changes: saves, results and the pictures are the
  same. Setting CW_STARTUP_TIMELINE prints how long each step of starting takes.
- The map is easier to read when you zoom in close. Rival companies' plants now show in their
  industry's colour with a dark roof and are about 60 percent of the size of yours, while your
  own are full size with a gold roof and the plant count on top. Cities no longer look like
  identical grey blocks: ports have cranes and stacked containers, steel towns have tall stacks,
  car towns have a long assembly shed, and the rest stay as towers. Town and city names are in
  plain sentence case in one weight, and only region names keep the spaced capital letters. Names
  no longer overlap each other or sit on top of a building: when two compete, the region name
  gives way to the city name, and the city name to your own plant badge, and a name that is
  showing stays put instead of blinking while you pan. Trucks, trains and ships keep at least two
  vehicle lengths apart, so a busy road looks busy without becoming one unbroken line, and they
  carry their owner's colour: gold for yours, the industry colour for a rival's, grey for outside
  carriers. On the desktop app the buildings and names are now drawn in the background like the
  ground, so panning and zooming close in stays smooth.
- Saves from the earlier 1.9 previews carry on without chapter goals until the next chapter starts, and
  the goal list and achievements are saved with the career. The save format number does not change.
- Saves written by this version cannot be opened by older versions of the game. Careers saved in
  1.8.0 and the earlier 1.9 previews open as normal, carry on without scenario history (their
  dates are not invented backwards) and are saved in the new format from then on.
- The map is much smoother on Windows and Linux, most of all on big screens. The ground, the day and
  night shading, the clouds and the menu globe are now painted ahead of time in the background, and
  while you drag or zoom the game slides the last finished picture into place instead of redrawing it,
  so moving the map no longer waits on drawing. A fresh picture replaces it a moment later.
- A new install with no graphics choice saved starts on Medium when the window is large or the
  computer is drawing in software, so the first look is smooth. Your own choice is never changed.
- Tooling: a 1.9 cast proposal, not wired into the game. `content/cast-1.9.json` lists 40 fictional people (ten per scenario, with voice notes), `tools/cast_portraits_v2.py` draws 32 by 32 busts with neutral, pleased and displeased expressions, a derived 16 by 16 version, 64 by 64 office portraits for chief executives and a larger extras kit, written to `apple/Resources/cast-portraits-v2.json`. Awaiting owner approval of the roster and portraits. Second pass: clearer pleased and displeased faces, seven head shapes with varied noses, eye spacing, ears and necks, softer women's faces with jewellery, repainted 64 by 64 office portraits with a trade object on the wall, era clothing, lifted deep skin tones and unique names in the extras sample.

### Fixed

- No button is out of reach any more. Every pop-up window in the game (the game menu, pricing, the board's offer, a news story, giving to a candidate, bidding on a contract, dismissing an executive and the rest) now scrolls its body on a short window or a phone, with its buttons always in view. A test draws the pop-ups at a short desktop size and at phone size, and another fails the build if a new pop-up is added without a scrolling body.
- Every action now answers. When a command is accepted, a short message appears at the bottom of the screen saying what happened (for example that a wage offer is set and staff respond when the week closes, or that a gift will be disclosed in the paper next week). Before, a success was shown only in Settings. The research and marketing budget sliders also now say when they are refused instead of failing silently.
- Refusals now explain themselves in plain words. A rejected action used to be able to show the engine's internal text; it now always says what is wrong and what to do about it, the same wording as the iPhone and Mac app.
- The Stats screen now closes with Escape or the Android back button, like every other screen.
- Zoomed far out, the new map no longer shows broken land at the world's edge. Beyond the scenario
  the world now follows the real coastlines, with smooth shores, flat land in the same colours as the
  terrain, and detail that fades with distance, instead of coarse slabs, long streaks and stair-step
  coasts. The scenario's own terrain blends into it without a seam.
- On the classic map, plants no longer stand in lakes or the sea. A plant whose usual spot beside its
  region's hub is over water is moved along the way to the hub, and round it, to the nearest dry spot
  inside the region, the same one every time.
- On the new map, plants are now a believable size. A plant stands a few hundred metres to about two
  kilometres across and is never taller than it is wide, so a city's plants no longer dwarf the
  counties around them. They never stand on lakes or the sea: a plant whose spot is water slides along
  the ring, then inward, until it is on dry land, and the same goes for the downtown blocks. Every
  sector has a new, cleaner look from any angle and any tilt: low halls with roof detail, tanks,
  stacks, cranes, silos and towers, with your firm's gold on the roofs. The classic map is unchanged.
- The new map (preview) on the desktop no longer lags, jitters or goes black. While you drag or zoom, the last finished picture is carried to where the camera is now, so the ground follows you at once and names and markers never slide against it. The picture is drawn wider than the window, so a pan or a zoom out shows real map instead of an empty edge, and the far edge of the world is calm sea instead of black. Pictures are drawn at the window's real pixel size when still (and at three quarters of it while you move, sharpening within a moment of stopping), smoothed instead of blocky, and the ground texture is finer. Click a plant on the new map to open that division, or the rival company's page for a rival plant, and hover one for its company, industry and plant count.
- Your own share orders now cost what they fill and no more. A buy order used to take your cash when
  you placed it and then charge the price again when it filled, and the unused part of your limit was
  never given back; now the cash is held once, the fill spends it, and whatever is left (a price under
  your limit, a part fill, a cancelled order) returns to you straight away. Sales always paid once.
- On a computer, the space bar, N and the 1, 2 and 3 keys no longer play, step or speed up the game while
  you are typing in a text box, and Enter or Space on a focused button now presses that button instead
  of also running the shortcut. Tab now goes through the sidebar first, then the page from top to bottom.
- With large text on a phone (130 percent), the bottom bar no longer breaks "Portfolio" in two, the
  Markets tabs stay on one line, the economy summary wraps inside its card, and the Research level
  header and its "what the next level buys" numbers no longer clip or break.
- Buying and selling shares with the outside market no longer makes shares up or loses cash. A trade
  with outside investors now runs against investors who really hold the company or have the money, a
  company's unused buy order returns to its cash instead of locking it a second time, a company that sells
  shares books the right cost, and a company that already holds shares in another can buy more of it (the
  check against ownership loops pointed the wrong way).
- Public works contracts are now a fair fight and not a money tap. Rival bids sit near the real
  cost plus a normal margin of 8 to 11 percent (they used to add 10 to 22), every firm with a plant
  can bid, firms that keep their books in another currency can win in Europe, and the works run over
  the estimate by 0 to 8 percent that nobody sees until the bill, so the lowest bidder often finds
  the job cost more than it thought. The state pays as the work progresses, not in lumps a quarter.
  A contractor now clears about 2 to 3 percent on a job, not 12 to 15.
- The state treasury no longer piles up money for ever. It aims to hold thirteen weeks of its
  income. When it holds more it spends more, opens public works twice as often and takes less tax
  from wages (down to 8 percent from 20); when it holds less it cuts back, opens no new works and
  takes a little more (up to 22). A three-year treasury used to end at about thirteen times where
  it began; it now wanders between one and a quarter and five times, with deficits as well as surpluses.
- Share prices now open where they trade a quarter later. They used to open at about half of what
  the companies' earnings supported and double in the first year in every scenario, which made
  everything look like a bargain. The first-year rise is now near zero to ten percent.
- Rivals only give campaign money out of what they earned that quarter, so a gift no longer tips
  a firm into a losing quarter (the first-year losing share is back where it was before politics).

## [1.8.0] - 2026-10-29

A living map and a deeper company: true 3D voxel buildings and vehicles on the real Earth with seasons and satellite clouds, trucks and trains on real interstates and railways, a clean Freight mode, more map modes, full company financials with customizable charts, deeper views of markets, regions, divisions, freight, rivals and the economy, markets that respond to stock, spare capacity, imports and inflation, choose previews or full releases and install any version from 1.8 on, one copy of the game at a time, faster weeks, and an 8-bit interface. Careers saved in 1.7.1 and the 1.8 previews load in 1.8.0 and carry on.

### Added

- Choose your updates. Settings, Updates now asks whether you want full releases or previews.
  It starts on the kind of build you installed, and the game follows your choice when it checks
  for updates. If you are on a preview and switch to full releases, you are offered the newest
  full release even when its number is lower than your preview, and the game says so.
- Install any version from 1.8 preview 3 on. Choose a version in Settings, Updates lists every
  release on your channel, newest first, with its date and a line about what changed, and marks
  the one you have. Going back to an older version first warns that careers saved by this version
  may not open in the older one, and copies your saves, settings and custom scenarios to a dated
  backup folder whose location is shown. On Windows the game removes the newer install and puts
  the older one in the same folder; on Linux it opens the release page (install the package with
  `sudo apt install --allow-downgrades`); on Android, which will not install an older version
  over a newer one, it explains that going back needs an uninstall, which deletes the careers on
  the device. Versions before 1.8 preview 3 are not offered, because they cannot open newer saves
  or come back by themselves.
- Wind a company down. A company with nothing left to run (no working site, no stake in another
  company, no open bills) that can pay everyone it owes can now close itself: its remaining sites
  and stock are sold at salvage value, lenders and unpaid bills are paid in full, and the rest goes
  to the shareholders. Rival companies do the same after half a year with nothing running, so
  about three idle, money-losing shells per game close instead of bleeding cash. Your main company
  cannot be wound down.
- Market analytics split the companies losing money into established companies, new entrants and
  shells with no working plant, so a rise in losses can be told apart from young or idle firms.
- Market analytics report a new sales-weighted asking price for each good, which shows what sellers
  that actually sold were asking. The existing median asking price is unchanged, so older servers
  and app versions keep working.
- Market depth for every good: tap a good on the Markets screen to see how much is made, sold,
  imported and exported each week, the stock held and how many weeks of sales it covers, your
  share of sales over time, the top sellers and buyers with their shares, and in plain words
  why the price is moving this week (buyers short of stock, unsold stock on the shelves,
  reliance on imports, or spare capacity for services).
- Region dossiers: tap a region for its workforce and how many are without a job, wages by
  skill, land price, what households spend their money on, who competes there in each sector
  with their shares, and your divisions there with their profit, with charts over time.
- Division operations: each division shows how hard its plants run, what it made against what
  it sold, and what one lot costs (inputs, labour, upkeep, land, depreciation and freight)
  against its price, with the margin per lot and charts of output, use and cost per lot.
- Freight stats on the company shipping panel: lots moved, cost per lot, who carried them
  (your own carriers, other companies or outside carriers when lanes are full), and your own
  carriers' capacity used and idle, week by week.
- A rivals board: every company side by side (revenue, profit, cash, debt, share price,
  divisions and best market share), sorted by any column. Pick one to chart it against you by
  quarter and see the goods you both sell, head to head.
- Economy history in the economy panel: the corridor share index, the bank rate and inflation,
  the price level, companies operating and gone, raids and household spending, with date ranges.
- The financials, the new charts and these systems displays are on iPhone and iPad too, in the same
  8-bit style.
- Five years of weekly history behind these displays. Saves from earlier versions load and start
  the history from the next week.
- Deeper company financials: every company page and the Stats page have tabs for an overview,
  the income statement, the balance sheet, the cash flow statement, divisions and ratios. Pick
  weekly, quarterly or yearly periods and compare the last several side by side. Ratios cover
  gross and net margin, return on equity and on assets, debt to equity, the current ratio,
  interest cover and revenue growth.
- A cash flow statement for every period: opening cash, operating, investing, financing and tax,
  and closing cash, worked out from the company's own books so it always adds up.
- Division results by quarter: revenue, costs, profit, plants and market share for each division.
- New charts across the app (company pages, Stats, share and goods details, the economy panel): line,
  bar or area, date ranges from four weeks to everything kept, weekly, quarterly or yearly points,
  several series at once with a legend (your revenue against the two largest rivals in your sector
  whose figures you can see, a share against the corridor index, a good against its reference
  price), the value under the pointer or finger, and dates such as 2001 Q3 along the bottom. A
  quarter or year still under way is marked "to date".
- Longer history: ten years of weekly share and goods prices, a year of weekly statements and
  quarterly statements for the whole career. Saves from earlier versions still load and start
  their longer history from the year of prices they already hold.
- Every company on the stock board shows its statements, floated or not, and area charts draw the
  largest series at the back with every line on top, so a balance sheet shows assets, liabilities
  and equity together.
- Seven more map modes: your share, competition, demand, workforce skill, infrastructure (roads,
  power and broadband), land price and population, each with a legend showing what its colours
  mean.
- More map settings: countryside, rivals' buildings, interstates and seasons on or off, and labels
  (off, cities, or cities and regions).
- Interstates are drawn as 8-bit roads with a dark edge, grey asphalt and, up close, a dashed gold
  centre line, over the regions' shading and under traffic and buildings, from the scenario's
  framing inwards.
- Zoomed in, the countryside fills in as a voxel diorama on the real ground: forests (pines in the
  north), farm fields and barns, rocks on dry land, and houses round every city that spread out in
  a boom and pull in during a recession. Trees turn in the autumn and everything wears snow in
  winter.
- Voxel trucks, trains on visible tracks, ships on the lakes and cargo planes carry the freight up
  close; the lanes you use run in your gold livery. Trucks follow the real interstates and trains
  the real railways (Natural Earth, public domain) between the region hubs, not straight lines.
- The map tells the story: a plant still going up shows as a building site with scaffold and a
  crane, a division adding or retooling plants has a crane beside it, a mothballed one goes dark,
  and one you have just taken over flies a gold flag for six weeks. Rivals' sites and closures show
  the same way. In a boom cranes rise beside the cities; in a slowdown or recession their lights dim.
- The real Earth under the map: NASA's Blue Marble imagery (public domain) on the globe, the menu and
  the scenario, sharp close up. The seasons follow the game's calendar: a snow line that creeps south
  in winter, autumn colour, and browner winters in the mid-latitudes, half a year apart in the south.
  Over it your regions lie flat and see-through. Switch it off under Settings, Satellite Earth, for the
  painted map with raised regions. `tools/earth_tex.py` bakes the images.
- Zoomed in, your divisions stand on the map as front-on, cel-shaded voxel buildings, square to
  the map like classic 8-bit games, one model per industry (a farm
  with barn and silos, a mine headframe, a refinery, a chemical works, a factory, a building site,
  a port, a shop, a hospital, an office tower, a studio, a mast, apartments, a base, a bank) in
  three sizes that grow with the division's plants. Cities on the map are voxel city blocks too,
  a town, a city or a metropolis by population, a step smaller so your buildings stand out.
  At the scenario's framing they are small badges instead, and further out nothing marks them.
  Zoomed in, rivals' plants stand there too, smaller and greyed, so you can see who you face where.
  `tools/voxel_sprites.py` bakes them.
- Zoomed in on Android, Windows and Linux, the map's traffic becomes little voxel vehicles doing
  the business: trucks on road lanes, trains of a locomotive and wagons on a thin track on rail
  lanes, cargo ships on the lakes (never over land), cars on the highways and cargo planes with a
  short faint contrail overhead. Each faces the way it is moving, even on a turned map. Busier
  lanes carry more of them, and lanes where you ship or hold capacity run in your gold livery.
  Zoomed out the traffic stays as dots. `tools/voxel_vehicles.py` bakes the sprites.
- Turn the map: twist with two fingers, or drag with the right mouse button on desktop. Buildings
  and labels stay upright, and an N button turns it back to north. Dragging now reaches almost to
  the poles.
- Android adaptive launcher icon with a themed (monochrome) layer, so Android 8 and later no longer
  shows the icon in a white circle.
- Google Play listing assets: the 512 pixel icon, a 1024 by 500 feature graphic built from the
  game's own menu and globe, and draft listing copy for review (`store/play/`).
- Store declaration drafts: one table of what the app sends, mapped onto App Store App Privacy and
  Google Play Data safety and app content answers (`store/declarations.md`); the privacy policy
  draft now covers the desktop and direct-download update check and where each platform keeps the
  analytics switch.
- App Store screenshots at the sizes Connect accepts, rendered from a real career: iPhone 6.9-inch (1320 x 2868) and 13-inch iPad (2064 x 2752), flattened to RGB because a screenshot with an alpha channel is rejected. The Apple smoke workflow collects them as the `store-screenshots` artifact and the test asserts the PNG carries no alpha.
- The map is now 3D. As you zoom in it tilts away into the distance, and the scenario's regions
  stand up as lit tiles whose height shows the layer you are looking at, rising and falling as you
  switch layers. The globe is lit by the sun, with an atmosphere, a glint on the ocean, land
  coloured by climate, and a night side that fades in smoothly with cities glowing in the dark.
  Your divisions stand as buildings with lit windows and their plant counts, big cities get
  skylines with blinking rooftop lights, freight moves along the lanes, cars run the highways up
  close, planes cross between the big cities trailing contrails, shallow water glows along the
  coasts, the selected region glows, and a new week sends a ring out from every plant. A 3D button
  flattens the map again.
- Real clouds: the map and the menu globe carry a real satellite cloud map of the whole Earth,
  with its fronts, storms and tropical clusters, drifting west on the trade winds and east on the
  westerlies. Each scenario has its own sharp close-up clouds, and clouds clear as you zoom in.
  Clouds can be off, thin, light or heavy (heavy clouds cast shadows), set in Settings or in one
  tap with the new cloud button on the map. Cloud imagery:
  Solar System Scope (CC BY 4.0), based on NASA Blue Marble.
- A sharper 8-bit look: stepped corners, hard bevelled edges and hard shadows on panels and
  buttons, and a pixel font (Silkscreen, SIL Open Font License) for headings, labels, buttons and
  tabs. Body text and figures stay in the regular font so they are easy to read. No glass or blur.
  On iPhone, iPad and Mac the app no longer uses iOS 26's Liquid Glass: system bars, buttons and
  sheets are solid and gold-accented to match.
- iPad Split View and Slide Over are checked at a third, a half and two thirds of the screen in
  both orientations; the week controls stay pinned on screen at every width, where at half width
  Next week used to scroll out of reach. Snapshots are kept in `evidence/ipad-multitasking/`.
- The main menu's globe now turns in sunlight with its night side lit by cities, gold trade
  routes arc between the world's great cities, satellites circle it, the sun glares from the
  side, and a band of light crosses the logo.
- Graphics settings: Low, Medium, High and Ultra presets, and separate choices for map detail,
  3D tilt, raised regions, lighting, day and night, city lights, traffic, buildings,
  frame rate (30, 60 or unlimited), animations and an on-screen frame counter. Low looks and costs
  the same as before. Moving effects only redraw what moves, at the chosen frame rate, and stop
  when the map is off screen.
- Google Play can take a release: the release workflow builds a signed Android App Bundle, verifies its signature, manifest and arm64 library, and attaches it to the release. The APK stays for direct downloads.
- Notes for Review for the first App Store submission: the offline game, the anonymous market snapshot and its switch, and the absence of purchases.

### Changed

- Faster weeks in long careers. The weekly statements archive and the systems history now read
  each market once per week instead of once per company and division, cutting their cost by about
  two thirds: a week ten years into a career runs roughly a tenth faster. Results are identical.
- Smoother top speed on desktop. The autosave every four weeks no longer holds up the clock while
  the file is written to disk, and the time a week takes now counts toward its slot, so 4 weeks a
  second really is 4 weeks a second instead of slipping on busy weeks.
- Faster market clearing. The weekly spot markets no longer recheck the strategic reserve's price
  history once per region for every good, so clearing the markets takes about a third less time
  (roughly 1.4 ms less per week ten years in) and rival planning reads each import price once per
  week instead of once per idea. Results are identical.
- Fewer hitches on iPhone and iPad at top speed. The autosave every four weeks now writes its
  file in the background instead of on the screen's thread, and the save list is no longer reread
  from disk on every refresh. In the 4x test the longest freeze fell from a little over a second
  to about 0.8 seconds; switching tabs now catches for at most about 0.3 seconds.
- Export ports grow with use. When a state's exports of a good fill its port for a week, the
  port gains one percent more room, so surpluses no longer pile up at a port sized for the
  plants that ran at the start. Grain, for example, now leaves the corridor instead of sitting
  in silos at a discount.
- Markets respond to real supply and demand. A good stops creeping above its normal price just
  because sellers sold out: prices now rise only when the factories that buy it are actually short,
  and fall when unsold stock piles up beyond a few weeks of sales, by at most 2 percent a week.
  Most industrial goods now trade close to their normal price instead of 8 to 12 percent over it.
- Services such as care, telecom, software and advertising price on spare capacity: a provider
  with idle capacity cuts its price (up to 20 percent) to win work from rivals, and one that is
  sold out charges up to 9 percent more.
- Goods the corridor mostly imports, such as fuel and petrochemical feedstock, now sell at home for
  just under the import price, and rival companies are more willing to build plants that replace
  those imports. Building one yourself is now a clearer opportunity.
- Freight carriers trim their running rate when they run under 85 percent full, measured by how
  far loads actually travel, but never while their own routes are turning much freight away to
  outside carriers. Less carrying capacity goes to waste and slightly less freight has to go
  outside.
- Rival companies launch at most one market raid a year. Raids used to snowball as each one left
  grudges that invited the next, and over a long career more and more healthy companies slipped
  into losses from raid write-offs and failed campaigns. Raiding still happens, and you can raid
  as often as before.
- Refineries and gas plants shift their output toward the products that sell. A refinery can move
  up to a quarter of a product's share of its run to the others, for example from gasoline that can
  only be exported toward fuel the corridor imports. Its total output never grows.
- A refinery's or mill's by-products can always leave through the region's export market, even
  when the plant was built after the game started. Gasoline no longer piles up unsold for years.
- When you set production by hand, service and freight divisions no longer keep running at full
  cost for customers they do not have. They follow what they sell plus a margin, up to the rate you
  set, as rival companies' do. Lock the rate to hold them at it anyway. The CFO now says plainly
  when a division runs far above what it sells and offers to match output to demand.
- Goods that shoppers buy, such as food and retail goods, now rise in price when shoppers find
  shelves empty, and stay put when they find what they want. Goods nobody at home buys, that only
  leave as exports, no longer creep up in price because the seller's shelf is empty.
- Buildings, city blocks, the countryside and every vehicle are true 3D voxel models, drawn from the
  camera's angle each frame: turn the map and you see their sides, vehicles turn as they follow the
  road, and the sun lights a fixed side of each building as you go round it.
- The Freight mode is redrawn: each route is a clean arc between its two hubs over a darkened map,
  with one coloured stripe per company that carries goods on it (yours in gold), wider where more
  freight moves and dashed for water, and a legend naming the companies. Clouds step aside while it
  is open.
- Freight routes no longer show outside the Freight mode. Elsewhere trucks drive on the real
  interstates and trains on the real railways, which are now drawn when zoomed in; a route with no
  road or track simply shows no vehicles.
- The requirement ledger and release evidence now record every uploaded TestFlight build from 5 to 15 in `evidence/releases/testflight-builds-5-15.md`.

### Fixed

- Only one copy of the game opens on Windows and Linux. Starting it again brings the open game to
  the front instead of opening a second copy, so two copies can no longer write the same saves. If
  the open copy has stopped responding, the new one says so and does not open.
- Updates and version changes on Windows now wait for every copy of the game to close before
  installing. A copy still open after a minute is asked to close, and after 15 more seconds it is
  ended, so the installer never runs while the game's files are in use. If a copy cannot be closed,
  nothing is installed and the game says so.
- Installing or uninstalling on Windows while the game is open no longer gets stuck. The installer
  now closes the running game first, and ends it if it does not close within 15 seconds.
- Freight space no longer sits empty after companies began moving their own goods between
  states. A rival used to size a new pipeline on everything it made in a state rather than what
  it actually shipped, and point it at the busiest truck route rather than the one its goods
  took, so a pipeline built for a few dozen loads a week ran one percent full. Pipelines are now
  sized on the company's own loads on the route and pointed where its goods go. Carrier space is
  about 72 percent used again, up from 54.
- Freight and service prices keep up with inflation. Their normal price was fixed at the opening
  level while wages rose about three percent a year, so carriers and other service firms earned
  less every year. Freight rates and the normal price of every service now rise with the
  economy's price level, for players and rivals alike.
- Carving out a division no longer leaves the parent paying for supplies delivered to a state
  where it has nothing left to use them. Those purchase contracts end at the carve-out with no
  penalty for either side; supplies the new company uses go with it, as before.
- Pig iron pays again. The one integrated steel company that makes pig iron used to sell all of
  it abroad at the cheap export price while its own steel mill in the next state bought the same
  amount from abroad at the dear import price, and it lost money every quarter. A company now
  ships its own stock to its own factories in other states, paying only the freight. Its pig iron
  imports fell from about 80 loads a week to none, and it now earns a 2 to 5 percent margin.
- A carved-out division takes its contracts with it. When a company split a steel works into a
  subsidiary, the old company kept that works' steel sales contracts and paid a late-delivery
  penalty on them every week. Sales and purchase contracts for what the division makes and uses
  now move to the new company, and any contract whose seller no longer makes the good where the
  contract says now ships from where it does.
- Careers saved in 1.8 preview 1 and preview 2 load in this version and keep playing. The save
  format records its layout version, and an older save is converted on load, with the new market
  figures starting empty and filling in from the first week played. Saves written by this version
  do not open in older versions, which refuse them with a clear version message.
- Charts of levels, such as wages, land prices, the workforce, weeks of cover, stock, prices,
  share prices, cash and the balance sheet, now fit their scale to the figures shown, so real
  movement no longer reads as a flat line. Flows per week and bar charts still start at zero.
- A division's utilisation is measured against what it could make this week at the season's
  harvest, so a farm in a good season reads up to 100 percent instead of 130.
- The rivals board shows each company's net margin over 13 weeks in place of its best market
  share, which read 100 percent for nearly everyone. Market shares stay in the head to head.
- Banks count the interest they earn as revenue on the rivals board, in their statements and in
  their charts, alongside the premiums insurers already counted.
- Market depth lays its charts out in even rows of two on wide screens, without the large gap
  under the first chart.
- Dashed road markings stay painted on the road as the camera moves: the interstates' gold centre
  line and the railway sleepers no longer slide along the track when you pan, tilt, zoom or turn the
  map, and the dashes on sea routes stay in place along their arc.
- The Freight mode is clearer: it shows the 30 busiest routes plus every route you use, with
  rivals and outside carriers drawn fainter so your gold reads first, and no cars or planes move
  over the routes while it is open.
- On iPhone and iPad the roads, borders and buildings no longer slide against the satellite ground
  as you pan, tilt or turn the map: the photo is now laid on in true perspective, raised regions
  carry their own roads, and buildings are placed along the ground rather than across the screen.
- No more pulsing: the rings round buildings, the weekly ripple, the breathing selection outline
  and the menu's pulsing scenario glow are gone; rooftop lights are steady.
- Traffic, planes, clouds and the sun stop when the game is paused and run faster at higher
  speeds, instead of moving on regardless.
- Freight and cars keep a steady pace when you pan or zoom the map; they no longer jump or speed
  up as the camera moves.
- Cars and freight run under buildings, and buildings and labels stand above the clouds, instead
  of traffic being drawn over everything.
- On iPhone and iPad the pause banner no longer jumps or resizes, answering a decision card no
  longer tears its sheet down mid-close, and Continue resumes time at the speed it was running.
- On iPhone and iPad the app no longer stalls at the top speed: the game runs off the interface
  thread and the screen refreshes at most a few times a second at high speed. Every tab now has
  the pause and speed buttons, not only the map, and so does every tab on Android phones.
- Android back now returns one level at a time, closing settings, overlays, the new-game steps,
  the load and scenario editor screens, and stepping back through companies opened from a company
  page, instead of leaving the app. From another tab it returns to the map first.
- On Android 15 and later, the menu, settings, new-game, load, scenario editor and tablet screens
  keep clear of the status and navigation bars.
- A build installed from Google Play no longer offers the GitHub self-updater, because Play requires updates to come through Play. The direct-download APK still updates itself.

## [1.7.1] - 2026-10-28

Fixes and depth from the first week of Lone Star: no instant raids on new players, no stuck pauses, plant crews and research that no longer bleed a new company, every market trading with smooth prices, company pages with logos and a face for every CEO, division detail, readable freight, raid buttons and visible rival personalities, a CFO who says why you are losing money, faster weeks, scenario dates, and every screen on iPhone, iPad and Android. Saves from 1.7.0 do not load in 1.7.1.

### Added

- Phones and iPad audited against every 1.7.1 desktop screen (stuck-pause banner and pause settings, company pages, division detail, freight sections and lane panel, CFO advisor, Rivals card, raid panel and rival tags, scenario dates, stock target label, tutorial research step). Two gaps closed: on your own company's page, tapping a division opens its detail on iPhone, iPad and Android; and on iPhone and iPad a region board now lists "Your divisions here", each opening its detail, as Android and desktop already did.

- Company pages. Tap any company in the stock list, the stock dialog, a rival's dossier, a region board or a news item to open its page. Listed companies show the share price chart, valuation, a financial summary, divisions and plants by region, holders, subsidiaries and joint ventures, recent moves, grudges and friends, news and Buy and Sell. Private companies show only what is public: name, logo, chief executive, sector, regions, size band and public moves. Your own companies show everything.
- Every company has a logo, drawn in 8-bit pixels from its name from a fixed set of plain shapes (stars, arrows, wheat, drops, gears, towers, waves, monograms), the same on every platform. A tool refuses any symbol that looks like a banned shape.
- Every company has a chief executive with a face. Firms outside the twelve-person cast get a generated, fictional chief with a portrait, name, temperament and background, shown in the stock dialog.

- Division detail. Tapping a division on the map, in the region board's "Your divisions here",
  in the CEO Office or on the company page opens a detail view with its weekly financials
  (revenue, each cost line, operating profit, margin, a revenue trend, capital invested and
  book value), operating strategy (what the recipe does, pricing posture, transfer price,
  shipping and stock target), inputs (weekly need, source, price, stock and weeks of cover),
  outputs including by-products (made, sold, stored, price and buyers), plants (status,
  utilisation, age, staffing) and labour (workers by tier, wage against the region, payroll,
  union state, shortages). Pricing, transfer price, stock target, shipping and wage offers can
  be changed from it. Results are estimated from the plants' last week and your closed sales at
  today's asking prices. The report is read only and does not change world state or hashes.

- Raid from where you see a rival. Every rival row (region board, map region sheet, dossier and
  stock page) now carries a Raid button that opens the engine's quote: success chance, plants at
  stake, price, the rival's defence, any repeat-raid surcharge and a budget slider. When a raid is
  not open the panel says why in one line and, when a plant of yours in that market would fix it,
  offers a Build button. Compose gets the raid panel for the first time.
- Rivals show their personalities. Rival rows carry the chief executive's portrait and name, a
  temperament tag and grudge or ally marks. The inbox lists rival moves and names the chief and
  temperament behind each move and raid. A compact Rivals card in the CEO Office lists the groups
  with a grudge against you, your allies and who you can raid now with the quoted chance.

- Fair opening: rivals can no longer raid a new company or a newly opened division for its
  first 26 weeks. In Texas Oil Patch 1981 (and the other scenarios) the player's divisions were
  raided in the first weeks, before any marketing or defence could exist, and the game paused.
  Later raids are unchanged.
- The CFO. When a company has lost money over the last four weeks, the CEO Office now shows up
  to three reasons, biggest first, in plain English with what each costs a week and one button
  that fixes it: pause research, stop marketing, stop training, stop quality spending, price a
  good above what it costs to make, or let the plants plan production again. A company that is
  making money sees nothing.

### Changed

- Freight you can read at a glance (1.7.1). Every division and the CEO Office now have a
  Shipping section in plain words: what the freight bill is each week and per load, how much of
  it went to your own carriers, other firms' carriers and outside carriers (with the premium the
  outside carriers cost you), the three lanes you use most and whether they are congested, your
  route policy in a sentence such as "Cheapest route: mostly truck, mainly Columbus to Chicago",
  and one suggestion with a quoted payback when it matters: build carrier plants on a lane where
  outside carriers take a lot of your money, or reserve loads on a busy lane. The route policy
  picker explains each choice in a line and shows what this division's last week of freight would
  have cost under it, before you pick. On the map, the Freight layer has a legend, lanes you own
  or ship on carry a gold edge, and tapping a lane opens a simple panel with its room, price,
  owners, your share and a reservation with its quote (price, weekly cost, expected saving).
  Freight alerts now say what is happening on the lane in figures and what to do about it. The
  screens call a lot of goods a load. A build suggestion has a Review this build button that
  opens the build dialog already filled in with the region, plant type and number of plants.
  Summaries are worked out by the engine; they add no mechanics. The Shipping figures are now
  kept in the save file, so they are still there after you load a game instead of staying empty
  until the next week closes (older saves load as before and fill in at the next week).
- Phone parity with the desktop app (1.7.1). The phone layouts now carry the desktop panels that
  were missing. On Android phones: the map shows decisions waiting, a pause and engine warnings,
  its layer chips scroll sideways instead of running off the screen, and a region's sheet scrolls
  and lists the rival leaders there (tap one for its dossier); the Inbox lists recent raids as
  Rival moves; the Portfolio lists your shareholdings with stake, value and the quarter's move;
  the CEO Office shows four-weekly results and marks a retooling division; Stats shows each
  holder's share of the votes. On iPhone and iPad: the Portfolio lists your shareholdings, the
  CEO Office shows four-weekly results, Stats shows each holder's share of the votes, and the
  Structure panel gains past activist campaigns, carve-out, activist win and internal-pricing tax
  totals, and sector names with a reputation bar.

- Every pause now says why and how to continue. A banner at the time controls on every screen,
  in the Compose and Apple apps, names the pause in plain words with one button: Answer opens
  the exact card, Continue resumes for everything else.
- A setting for which events stop the clock. By default time stops only for decisions that need
  an answer (cards, board votes and deal deadlines close at hand, the five-year score). Turn on
  Stop for warnings too to also stop for payment grace running out, a first strike or a rejected
  union counter.

### Fixed

- Market snapshots no longer skip when time runs fast. A snapshot was only sent when the week landed exactly on a multiple of five, so a run that stepped over one sent nothing. iPhone, iPad, Android, Windows and Linux now send when an advance crosses a five-week boundary.

- Every market trades and prices move smoothly. Goods that sat at a round placeholder price with
  nothing made or sold (maintenance, research and, in some scenarios, fertilizer, ore, rare
  earths, timber, vehicles, pharmaceuticals, building materials and natural gas liquids) now have
  a producer in every scenario, a new Plant Maintenance Services strategy supplies maintenance, and
  the Markets board no longer lists goods nothing makes or uses (training, water). Prices were
  swinging up and down every week or two because rivals changed prices only every fourth week on
  two rules that fought each other; every firm now sets its price every week from its stock cover
  and sales, a sixth of the way at a time, so prices follow supply and demand and settle. A
  corridor price no longer jumps when a small seller drops out for a week. Services no longer
  produce a third more than they sell, and no longer sit throttled below demand. A plant run down
  to its floor keeps one worker of each tier instead of idling for good, and rivals no longer
  retool the only plant making a good or reset every plant to 85 percent each review, which made
  their output swing against the weekly plan. Coastal Generation now opens in Los Angeles, where it has
  customers. This changes the world state of every scenario, so saves and replays from 1.7.0
  do not carry over.
- A division's stock target slider read "Company default" beside "26 weeks of inputs", which was
  only the slider's maximum. It now shows the real company default, such as "Company default: 4
  weeks", and notes that perishable inputs keep at most 2. The tutorial's research step told new
  players to fund research with a budget that lost them money. It now asks for a modest budget and
  shows one sized to your company: its cost a week, the weeks to the next level and what that
  level buys. Display only, no change to world state or hashes.

- Market snapshots now arrive from Android, Windows and Linux. Until now only the iPhone build sent
  its anonymous market-balance snapshot; the Compose app had no sender. It now posts one every five
  game weeks in the background, with a random install id and nothing else about you, and fails
  silently. A new Analytics switch in Settings turns it off. The iPhone build already sends the
  current snapshot format, since the snapshot comes straight from the engine.
- A new plant no longer pays a full crew for the whole build. Crews are hired in the last four
  weeks before a plant opens, so it opens staffed without half a year of idle wages. A hardware
  plant in Silicon Valley cost about $11,000 a week for 24 weeks before making anything.
- Research no longer burns cash at the technology frontier. A company that already has the best
  level it is allowed to buy stops spending its research budget until the frontier moves.
- Research is cheaper to start: the first levels cost $40,000, $160,000 and $360,000 instead of
  $100,000, $400,000 and $900,000.
- Faster weeks and a more responsive interface. A game week now takes about 20 to 40 percent
  less time in every scenario (Ruhr and Rhine 18.8 to 11.6 ms, Silicon Valley 12.8 to 9.4 ms,
  Texas 13.0 to 10.7 ms, Great Lakes 9.4 to 7.3 ms on the test machine) with identical results:
  freight route shapes are kept from week to week until the network changes, and rival
  expansion scoring reads each market once. Pixel icons, sector badges, portraits and the logo
  are drawn from a bitmap built once instead of hundreds of rectangles a frame, and the map
  keeps its projected shapes until the view moves, on Android, Windows, Linux and Apple.

- Every scenario now keeps its own calendar. The status bar, elections, chair terms, seasons,
  price paths, news, saves and chart axes read from the scenario start year, so Texas 1981 no
  longer shows "2000 W05" on both the Android and iPhone clients.
- Seed firms open at a fair share price. Their first quarter of earnings is unobserved, and the
  opening valuation assumed far more than the firms really earn, so shares such as Gulf Broadcast
  Network sat at several times fair value and slid for weeks. At week 5 the median price over fair
  value is now about 1.0 in every scenario (was up to 1.6), and firms priced over twice fair value
  fell from 17 to 20 of about 50 down to 2 to 8. Saved worlds from 1.7.0 are unaffected.
- Fictional firm and cast names no longer echo real companies or people (for example
  Anadarko Gas Partners, Lone Star Rail Freight, Bluebonnet Grocers, Golden State Power,
  Texoma Power and Light and Joel Rosenthal).

- Market snapshots now arrive from Android, Windows and Linux. Until now only the iPhone build sent
  its anonymous market-balance snapshot; the Compose app had no sender. It now posts one every five
  game weeks in the background, with a random install id and nothing else about you, and fails
  silently. A new Analytics switch in Settings turns it off. The iPhone build already sends the
  current snapshot format, since the snapshot comes straight from the engine.

- No more stuck pauses. The clock could stay stopped with no way to continue: a card that was
  answered or no longer applied (a union that settled, a strike that ended, a covenant that was
  cured, a review that cleared, a bid that closed) kept the pause, a pause could name a card the
  Inbox did not show, and a rival's card could stop the time bar. Cards that no longer describe the
  world now retire on their own, a pause that can no longer be answered clears itself, rivals'
  cards stay out of your Inbox and alerts, and the time bar only stops when the engine says so.
  Answering a card always clears its pause.

## [1.7.0] - 2026-10-27

Lone Star: supply chains you can own and contest, a shipping network, deeper corporate play, rivals with names and memories, and three new playable scenarios: Texas Oil Patch 1981, Silicon Valley 1995 and Ruhr and Rhine 1991 with currencies. Saves from 1.6 do not load in 1.7.0.

### Added

- Rival personalities (1.7 preview 5). Each rival now plays the way its chief executive's
  temperament says, across building, raids, bids, freight, storage, speculation, bonds, listings
  and joint ventures. Integrators buy up their suppliers and build their own stores, raiders
  raid, take lanes and spend more on marketing, financiers bid, float and borrow, speculators
  stockpile ahead of swings, builders build and the cautious sit on a bigger cash cushion and
  rarely start fights. Rivals without a named chief play their archetype's habit. A rival you
  raid, bid for or squeeze out of a freight lane holds a grudge and comes after you, and
  grudges fade over about a year. Joint venture partners and the two sides of a friendly deal
  become allies: allies are never raided or bid for and are the first asked to share a project.
  A rival's dossier now lists its grudges, its friends and the moves it has made lately.
  Difficulty changes only how sharp and how aggressive rivals are. Rivals with a speculator or
  integrator temperament now build their own warehouses, tank farms, silos and cold stores
  when the fees, spoilage or an expected price swing pay for one. The market snapshot gains
  per-temperament move counts and grudges and alliances formed.

- Currencies and exchange rates (1.7 preview 7), a mechanic any scenario can use. A scenario may
  have one country or several, each with its own money and central bank. Every firm keeps its
  books in the money of its home region, and each week the rates move with the countries'
  relative inflation, their central bank rates and a random shock. A currency can be pegged to
  another inside a band, like the 1991 exchange rate mechanism, and a strained peg can break:
  the band widens, as in 1992 and 1993 when the scenario follows its historical path. Sales
  paid in another currency are collected two weeks later at the rate of the day, and the
  difference is booked as a foreign exchange gain or loss. Gateway prices and wages follow each
  country's money. Contracts, loans, deposits, insurance, joint ventures and mergers stay inside
  one currency, a firm builds only in regions that use its money, and only firms keeping books in
  the lead currency hold stakes in other firms, which the exchange quotes in that currency. You
  see net worth and cash in a reporting currency you choose, company figures carry their own
  currency where it differs, and the economy card gains a foreign exchange section. Scenarios
  with one money are unchanged: their saves and world hashes are identical.
- Ruhr and Rhine, 1991 is playable (1.7 preview 7), the first scenario with more than one
  currency. Eighteen regions across Germany (the Ruhr, Cologne and Bonn, Hesse, the Palatinate,
  the Saar, Hamburg, Lower Saxony, Stuttgart, Munich and the new eastern states), the Netherlands
  (Rotterdam, Amsterdam, Limburg), Belgium (Antwerp, Liege), Luxembourg and France (Lorraine,
  Alsace), with the Deutsche Mark, guilder, Belgian and Luxembourg franc and French franc, the
  last three pegged to the mark. Rhine barge, rail, road, the Rotterdam and Antwerp pipelines to
  the Ruhr and North Sea gateways connect them. Fifty-five rival firms cover coal, steel,
  chemicals, autos, engineering, utilities, banks and logistics, and world prices follow coal and
  steel in decline, the reunification boom and the 1992 to 1993 recession. All regional numbers
  are game estimates built on NUTS areas, not statistics. You start with a steel mill in the
  Ruhr. The map draws on the globe and the corridor map on Android, desktop and Apple.
- A character cast (1.7 preview 5). Twelve fictional people, each with a pixel portrait, an age,
  a home town, a background and a temperament, now fill the named posts in the game. The central
  bank chair is always one of them and the chair's leaning toward high or low rates comes from
  who they are. The two party leaders, three state governors and the rival chief executives are
  drawn from the same twelve. Each scenario prefers its own people: Texas Oil Patch, 1981 starts
  with the Texas and Gulf crowd. Rival firms have a named chief executive with a temperament, and
  a rival that loses money for six four-week periods in a row can replace its chief executive.
  The new chief is chosen for a different approach, the old one sits out for two years, and the
  change is reported in the news. Open a rival's stock page, or a region board, to read its
  dossier: portrait, name, temperament, background and recent moves. The economy card shows the
  chair, the leaders and the governors with portraits, and news items about a person show theirs.
  A chief executive's temperament now steers how the rival uses bond borrowing, transfer pricing,
  listings, joint ventures and activist defence, and an activist campaign that forces out the
  chief executive replaces the named person too. Market snapshots gain a count of chief executive
  turnovers. Great Lakes worlds play differently
  from before because posts are now drawn from the cast; saves from earlier previews load with
  unnamed rival management.
- Silicon Valley, 1995 is playable (1.7 preview 7). Sixteen economic regions built from whole
  California counties (San Jose and Silicon Valley, San Francisco, Oakland and the East Bay, San
  Mateo, Marin and the North Bay, Sacramento, Stockton and Modesto, Fresno, Bakersfield, Los
  Angeles, Orange County, the Inland Empire, San Diego, Monterey, Santa Barbara and Ventura, and
  Redding), sized from the July 1995 Census estimates. Fifty-six rival firms cover chips and
  hardware, software, telecoms, defence and aerospace, studios, farms, banks and venture-style
  financiers, retail and construction, and the Bakersfield pipeline to Los Angeles and Oakland
  exist on day one. Five ports (Oakland, Los Angeles, San Diego, Stockton, Santa Barbara) share a
  Pacific sea system with gateway legs to Asia and the Pacific and the Panama route. Wages are a
  little lower than 2000, oil and gas are cheaper and chips dearer, and world prices follow a
  1995 to 2005 path with variance by default: the memory chip slide, the 2000 spike and the
  2001 to 2002 tech bust, with oil and grain moving modestly. You start with a chip and hardware
  maker in San Jose. The California map draws on the globe and the corridor map on Android,
  desktop and Apple; the Great Lakes and Texas map layers are byte for byte unchanged. Price
  families can now belong to one scenario only (the chips and electronics family), so older
  scenarios play exactly as before.
- Texas Oil Patch, 1981 is playable (1.7 preview 6). It has its own map and its own start:
  twenty-two economic regions built from whole counties across Texas, Oklahoma and Louisiana
  (Houston, Beaumont and Port Arthur, Dallas and Fort Worth, San Antonio, Austin, the Permian
  Basin, Corpus Christi, the Panhandle, El Paso, East Texas, the Rio Grande Valley, Lubbock,
  Abilene, Oklahoma City, Tulsa, Cushing, western Oklahoma, New Orleans, Baton Rouge, Lake
  Charles, Shreveport and Lafayette), sized from the 1980 census. Forty-five rival firms cover
  the oil chain (independent drillers, refiners, petrochemicals, savings and loans lending against
  rigs, farms and cattle, builders, carriers) and the pipelines from the Permian and Cushing to
  the Gulf Coast and across Louisiana already exist on day one. Six Gulf ports are linked by sea
  and by gateway legs to the Atlantic, the Caribbean and the Mississippi. Wages are lower and oil,
  gas, fuel, power and farm output are dearer than in 2000, and world prices follow the Texas
  1981 path with variance by default. You start with oil wells in the Permian. The Texas map
  draws on the globe and the corridor map on Android, desktop and Apple. Every scenario now
  picks its own regions, lanes, firms and starting balance from `content/scenarios/<id>/`;
  Great Lakes 2000 plays exactly as before (its saved games and replays are unchanged).
- Government and systemic events (1.7 preview 4). The party in power now also sets five
  market laws. The Workers' Party brings common carrier rules (owned pipelines, rail and ships
  sell spare capacity at a capped rate and may not lock a lane up with contracts), review of
  deals that buy a supplier or a customer once their market share reaches 35 percent, a
  strategic reserve (the government buys oil, ore and other raw goods in busts and sells in
  spikes) and nationalisation of failing strategic firms. The Commerce Party brings production
  quotas in extraction states (output held to 80 percent of capacity while a price is soft),
  bailout loans for failing strategic firms and privatisation of state firms once they earn.
  State firms price at cost plus five percent. Pipeline spills, port strikes, refinery fires,
  lane outages and harvest failures now hit the network with real probabilities, durations and
  effects on lanes, plants and stock. Rivals build pipelines on congested liquid and gas lanes
  and react to quotas, common carrier rules and the reserve. The freight congestion card now
  fires from lane fill data. The economy card lists laws in force, the reserve, quotas, state
  firms and recent disruptions; alerts appear only when a law or incident touches your
  companies. State rescues are rare: only large, operating-profitable strategic firms get one,
  and the reserve also sells when prices rise 10 percent over what it paid or in a supply shock.
  Telemetry snapshots (schema 4) carry law changes, reserve, rescue and incident
  counts.
- Corporate structure and integration (1.7 preview 4). Companies in one group now supply each other
  first: the engine keeps standing contracts between divisions that burn what another makes, ahead
  of any open-market sale. Each supplying division has one transfer price setting, from its cost
  through the market price (the default) to a markup. Pricing under market in a part-owned company
  takes value from its minority shareholders and can draw a challenge; profit moves between states'
  tax bills; a group supplier that keeps losing money is marked down by the market.
- Each division now has a reputation, built by quality spending and marketing and lost slowly,
  that earns a price premium and loyal customers in every market. Raids cost reputation as well as
  plants.
- Corporate bonds are priced off the central bank's ten-year yield plus a credit spread from
  leverage, coverage and size, with no grade gate. Buy and sell them on a bond list at the market
  price.
- Carve out a division into a subsidiary, list part of a subsidiary on the exchange keeping
  control, or spin it off to the parent's shareholders. Two groups can co-own a division as a
  joint venture with stated stakes, split its profit, and buy out or leave after 26 weeks.
- Activist investors press companies that fall far from their peak, miss board goals twice, stop a
  dividend or squeeze minority holders. Concede, negotiate or fight; if you do nothing the board
  answers after four weeks. Alerts appear only when a decision is needed.
- Rival firms borrow in the bond market, keep transfer prices honest toward minority holders (or
  tilt them toward the lower-taxed state), float subsidiaries when short of cash and share growth
  projects in joint ventures. A temperament table is the hook for the character AI.
- Market telemetry schema 4 reports groups, internal pricing, reputation, bonds, ventures,
  listings, spin-offs, activists and construction load. A Structure section in Markets on every
  platform and Command Center actions for every new verb.

- Owned logistics (1.7 preview 3). Freight is now lane capacity. Trucking, rail, pipelines and
  lake and sea shipping carry goods between regions; each mode has its own price, speed, smallest
  load, terminal needs and list of goods it may carry (pipelines liquids and gas only, cold goods
  by truck or rail). Carrier divisions give your group finite weekly capacity on the lanes they
  serve, and you ship on your own carriers first and at cost. Other shippers pay a price that
  rises smoothly as the lane fills; outside carriers take the overflow at a premium so goods
  never stop. Rail terminals and ports are buildable and open their region to every firm. Each
  division has a standing shipping policy (cheapest, fastest, own carriers first, most reliable,
  with an optional preferred mode or carrier) and the engine routes every shipment over up to
  three legs. Lane contracts reserve capacity for 4 to 52 weeks at a locked rate, so you can lock
  rivals off a lane you depend on. Great Lakes ports get lake shipping, and the data supports
  gateway sea legs for later scenarios. Alerts appear only for lanes you ship on: full for four
  weeks, a carrier rate hike, a rival reserving a lane. Rivals choose policies, build carriers
  where lanes overflow and sign lane contracts. Map freight layer with congestion colours, a lane
  panel, a shipping policy picker per division and Reserve lane in the Command Center, on
  Compose and SwiftUI. Snapshot schema 3 adds lane use, rates and the outside carrier share.

- Storage (1.7 preview 2). Goods now take up space. Every plant has a working yard, six weeks of
  what it uses and makes; anything beyond that sits in the region's outside storage for a weekly
  fee per lot, so goods never vanish for lack of room but a pile costs money. Four new logistics
  strategies you can build, with capex, a crew and a build time like any plant: Warehouse, Tank
  Farm (liquids and gas), Grain Silo (grain and bulk) and Cold Store (food, livestock and
  pharmaceuticals). Other firms' overflow fees are paid to storage owners with spare room.
  Perishables spoil at a fifth of the rate inside your own cold store or silo. Stock beyond the yard
  also pays a small holding cost. Each division has a stock target, one slider for weeks of
  inputs to keep, and grain is bought ahead in the harvest quarter by default, so the harvest
  glut no longer forces a fire sale. Buy to store lets you (and rivals) buy a good on the
  exchange into storage and release it later; the Markets good card has a Store section, and
  the Command Center has Stock target, Buy to store and Sell from store. Rivals run a simple
  version: they buy cheap, steadying world-price goods in a downturn into space they already
  have, and sell when prices are high or the cycle booms. The region board and each division
  show storage used against capacity. Alerts appear only when storage is nearly full, outside
  fees are a real cost, or spoilage is losing real money. Market snapshots now report storage
  use, outside fees, holding costs, spoilage and held goods.
- World commodity price paths, in every scenario. Oil, natural gas, coal, ore, steel, grain,
  fertilizer, chemicals, timber, rare earths and building materials now have an outside-world
  price that moves every week and sets what gateways charge to import and pay to export. The
  new-game screen offers three paths on every platform: Historical (the real shape, on the real
  dates), Historical with variance (the same shape with the timing and depth of each swing
  shifted by your game's seed), and Random (neutral prices that drift around where they began;
  busts come only from the business cycle). Each scenario sets a default. Great Lakes 2000 has
  its 2000 to 2008 oil and metals climb and the 2008 collapse; Texas 1981 has oil falling from
  its peak to the 1986 collapse. A collapse in world prices feeds the business cycle as a demand
  shock, and the cycle tilts prices a little in return, without counting the same swing twice.
  The Markets economy card lists each price family against day one and its change over the last
  quarter. The editor's price path field now takes effect. Price data is in
  `content/price-paths.json`, keyed by product family, so new products join a family with one line.
- Deeper product chains (1.7 preview 2). Plants can now make several products at once in a fixed
  split, and nothing a plant makes is left without a price or a buyer. Oil is a real chain:
  wells pump crude oil, and a refinery turns it into fuel, gasoline, jet fuel and petrochemical
  feedstock. Gas processing strips natural gas liquids from natural gas. Iron is a chain too: a
  blast furnace makes pig iron (its slag is sold as building materials), a basic oxygen mill
  makes steel from pig iron and scrap, and an electric arc furnace melts scrap alone; scrap comes
  out of steel works, component stamping and vehicle assembly. Mixed farms grow grain and raise
  livestock, and food processing turns both into food. Nine new goods: crude oil, gasoline, jet
  fuel, petrochemical feedstock, natural gas liquids, pig iron, steel scrap, grain and livestock.
  Seven new plant strategies, each with realistic circa 1980 to 2000 yields, and the build
  screens list a plant's by-products.
- Rivals plan and build the new chains with the same rules as you: a plant is valued on
  everything it makes, and a refinery counts as a good site when the corridor imports its fuel,
  gasoline, jet fuel or feedstock.
- Food, groceries, grain and livestock now spoil a few percent of unsold stock each week, and
  plants buy no more than two weeks of a perishable input.
- Scenario editor, on every platform. Take any built-in scenario and change its numbers:
  starting capital, difficulty, the opening economy, which rival firms start and how big and
  cash-rich they are, wage and demand levels in each region, and the laws in force in week one
  (corporate tax, wage floor, merger review, unions) and the world price path (historical,
  historical with variance, or random).
  Save, save as, delete, and start a game straight from the editor. Saved scenarios appear in
  the new-game picker beside the built-in ones, and every built-in
  scenario card has a Customize button. The editor is on the main menu everywhere.
- Custom scenarios are stored as versioned JSON files in the game's data folder, checked on
  save with plain-language messages and sane limits (at least three rivals must start).
  A save made from a custom scenario keeps its rivals and regional levels when it is loaded.
- A custom 8-bit icon set used everywhere. Navigation, the sidebar and status bar, menus, save,
  load, settings, search, quit, play, pause and the three speeds, next week, map zoom and globe
  buttons, every Command Center category, alerts, buy and sell, movement arrows, close and back
  are now hand-drawn pixel icons, the same pixels on Android, Windows, Linux, iPhone, iPad and
  Mac. They replace the stock Material and SF Symbols icons. New tooling checks that every icon
  the apps use exists and that every grid is 16 by 16.
- iPhone, iPad and Mac reach the 1.6 feature set:
  - A Command Center with every action in the game, searchable by category, each with a form
    built from the engine's list (pickers, sliders with an exact amount box, switches), a live
    preview and Submit. It opens from the CEO Office on iPhone and from the sidebar or the search
    box on iPad and Mac.
  - A Research screen with the technology ladder, progress, what the next level buys and research
    and marketing budgets on sliders.
  - An economy card on Markets: a fold-out panel on iPhone, a full column on iPad and Mac.
  - A new-game flow with scenario cards and art, coming-soon scenarios, difficulty, starting
    economy and starting capital, and a founding screen for starting with no company.
  - A main menu with a turning globe where each scenario's region glows and is named, and the
    sector icons flying in under the logo.
  - A tutorial of eight steps that tick off as you do them, each with a Show me button, docked on
    iPad and Mac and a slim bar on iPhone. Settings can restart it.
  - A load game list with Load and a confirmed Delete on each save.
  - On iPad and Mac, a desktop layout: a sidebar for every screen, a status bar with cash, profit,
    cash outlook, share price, net worth, the economy and the time controls, and multi-pane screens
    (map outliner, CEO Office beside results, economy beside stocks and commodities). Command with
    1 to 8 switches screens, Command K opens the Command Center, Command N plays a week and
    Command P plays or pauses.

### Changed

- Raids no longer have a thirteen-week cooldown: repeat raids on the same rival cost forty percent
  of the budget more for each one still on the record. A raider can take a whole division, but a
  bigger stake is harder to win; the defender no longer keeps a guaranteed plant.
- The forty-plant order cap is gone. Past a firm's construction capacity (forty plants plus a tenth
  of what it runs) building costs more and takes longer, smoothly.
- Bonds are no longer limited to grade A and B firms or priced by a coupon you type; the field
  now sets the most you will pay, and zero takes the market price.

- Plastics now use petrochemical feedstock and natural gas liquids, and the chemical plant uses
  feedstock beside fuel. Oil wells make crude oil, not fuel; fuel now comes from refineries.
- Automatic prices: a good sells out and rises only while the corridor is still importing it,
  and eases back toward the reference price when local supply already covers demand, instead of
  sitting at the ceiling. The ceiling is 95 percent of the cheapest import, so local goods win
  once normal freight is added.
- Gas, timber, pharmaceuticals, rare earths and building materials start with local producers,
  and so do the new chains: several rival firms open with an extra plant in another region.
  Starting saves and the cross-platform test hash change with the new content; saves from earlier
  versions do not load.
- The data format moved to schema 2 (by-products and spoilage). Schema 1 files still read.

- Sprawl overhead no longer jumps at 15 divisions. It grows smoothly with division count, and
  owning logistics divisions takes part of it off on top of logistics strength.
- Freight capacity per block, the freight reference price and the two seeded carriers were
  recalibrated so a carrier earns its keep from lane use. Crossroads Carriers and Oaken Freight
  Lines now survive nearly every seed instead of failing in most.

### Fixed

- Build forms, the Command Center and the market list quoted Great Lakes reference prices in every
  scenario, so a Texas or California career saw the wrong margins and prices. The catalogues now
  come from the career's own scenario on Android, desktop and Apple, and reload when a different
  career starts.
- Region boards showed no population in scenarios sized from a census other than 2000; they now
  show the scenario's own count, and no longer label it 2000.
- Rival oil firms now build refineries when the corridor imports fuel. The build test counted
  gasoline and jet fuel, which the corridor never imports, as missing room, so no rival ever
  built one while fuel imports ran at six times local output. Only the main product decides
  whether there is room; the by-products still count toward whether the plant pays. Over three
  years fuel imports fall from 86 to 72 percent of supply, and to about 61 percent at five years.
- Perishables spoil far less in your own cold store or silo: the loss falls by 80 percent for
  the part of the stock that fits in the space you own, up from half. The large food stock in
  the corridor is mostly the grocers' two weeks of input cover, which rots at the full rate
  without a cold store.

- A company's share value no longer jumps when another company buys into it. The valuation
  added the buyer's whole equity to the company being bought, so a rival taking half of your
  company multiplied its fair value per share about six times with cash and income unchanged,
  and selling shares into that spike produced false profits. The buyer's value now gains its
  stake in the company it holds, which is how look-through value was meant to work. In a
  96-seed growth-policy check, runs ending far above the normal range from this spike fell
  from 22 of 96 to 1 of 96 (that one is a genuine profit boom).

- Freight and advertising were made but never sold, so their plants were cut back to the
  minimum. Freight bills, advertising purchases and service inputs (software, telecom, research,
  maintenance, freight) are now paid to the firms that hold that service this week, in
  proportion to the stock they hold, and only the remainder goes to the outside sector.
- Fuel the corridor made while it imported fuel: asking the full import price put the delivered
  price above imports. Local sellers now stay under the import price.
- Seed supply contracts delivered from a firm's headquarters region even when the plant sat
  elsewhere, which could strip a plant's own inputs; they now deliver from the plant's region.
- Stock of food sat unsold in storage at twelve thousand lots; spoilage and shorter perishable
  cover bring it down.

## [1.6.1] - 2026-10-27

Android and desktop fixes from the first tester reports.

### Fixed

- The CEO Office crashed the moment it opened on phones when you had not founded a company yet:
  the founding screen tried to scroll inside the Office's own scrolling list.
- A large empty band above the map's top bar on phones: the map drew over the tutorial bar
  above it. The map now stays inside its own area and the phone tutorial bar is one slim row.
- The map's top bar showed a blank line instead of "No company yet" before you found one.
- The Office tab label wrapped onto two lines on phones; it now reads Office.
- Region cards on the founding screen sit two to a row on phones instead of one.

## [1.6.0] - 2026-10-27

A real economy and a real game shell: business cycles, a central bank with rotating chairs,
governments and laws; a globe main menu, scenario picker, difficulty and starting economy; a
Command Center for every action; research and economy screens; a desktop layout; fine-grained
sliders; load game; a tutorial; and in-game updates. Saves from 1.5.0 do not load in 1.6.0.

### Added

- A main menu on every platform. The game opens on it instead of jumping into the last save:
  Continue, New game with a scenario and a mode (guided, sandbox or five-year score), Settings
  and, on desktop, Quit.
- Exit to the main menu from a running career. The in-game menu (the map HUD on iPhone and Mac,
  the Menu tab on Android and desktop) saves, opens Settings or saves and returns to the menu.
- A full Settings page, also from the main menu: graphics (map detail low, medium or high,
  animations, and interface size on Android and desktop) and, on desktop, window mode
  (windowed, maximized, full screen) and resolution.

- A desktop layout for wide windows (Windows, Linux and large tablets) instead of the stretched
  phone screens: a sidebar for every screen, a status bar with cash, profit, cash outlook, share
  price, net worth and the time controls always in view, and dense multi-pane screens. The map
  sits between an outliner (alerts, your divisions, rival moves) and the selected region's board;
  the CEO Office shows results, a pricing table and divisions side by side; Markets shows the full
  stock and commodity tables together; Stats runs in two columns; Inbox lists decisions beside the
  open one; Portfolio tables your companies and your shareholdings.

- A Command Center on Android and desktop: every action in the game in one searchable list,
  grouped by category, each with a form built for it (pickers, sliders with exact amounts,
  switches), a live preview of what it would do and Submit. Ctrl+K opens it from anywhere on
  desktop.
- A Research screen: the technology ladder to level 20, progress and cost to the next level,
  what it buys, the industry frontier, and research and marketing budgets on sliders.
- An economy card on Markets (a fold-out panel on phones): the cycle phase, growth, inflation
  against target, the central bank, prime and ten-year rates with a history chart, the central
  bank chair and recent decisions, the government, its approval, the next election, laws in
  force and announced, and the news.
- Founding a company when you start with none: name, headquarters with wages and demand, first
  strategy by sector with capex, build time and margin, and capital on a slider.
- A guided tutorial of eight steps that tick off as you do them, each with a Show me button;
  docked on desktop, a slim bar on phones, replayable from Settings.
- Desktop: a grouped sidebar with icons and a company switcher, a status bar with the economy
  phase, the central bank rate and inflation, action search, keyboard shortcuts (Space plays or
  pauses, N next week, 1, 2 and 3 set the speed, F1 to F7 switch screens), and hover states.
- A new main menu on Android and desktop: a slowly turning globe with stars where each
  scenario's region glows and is named as it turns into view, the sector icons flying in from
  around the globe to settle under the logo, and Continue, New game, Load game, Settings and Quit.
- A new-game screen: scenario cards with art (Great Lakes 2000 to play; Texas Oil Patch 1981,
  Silicon Valley 1995 and Ruhr and Rhine 1991 coming soon), then how you start, difficulty, the
  economy on day one and starting capital.
- Load game: every save with its company, game week and date, newest first. Save now keeps its
  own save beside the autosave instead of overwriting it.
- Sliders instead of fixed choices, on every platform: a custom track with tick marks, a live
  readout of what the value means and nudge buttons for exact steps. Production target runs 0 to
  100 percent in 1 percent steps with the lots a week it gives; pricing against the market runs
  -50 to +50 percent and over cost 0 to 100 percent, each showing the price and margin per lot;
  raid size runs 0.5 to 4 to 1 in tenths; training and quality budgets slide up to a tenth of
  weekly revenue beside the typed amount; a merger remedy divests 1 to 50 percent in half steps.

- A launcher on desktop: a branded splash window with progress while the engine and world map
  load, then the game window centred at the chosen size.
- Updates from inside the game. At launch (switchable in Settings) the game reads the public
  release list; when a newer version is out the main menu shows it with its notes. On Windows
  "Update now" downloads the installer with a progress bar, installs it and reopens the game;
  Linux, Mac and Android open the download.
- Tester previews: preview builds show as 1.6.0-preview.N, follow pre-releases in the updater so
  each preview offers the next one and then the final release, and install over each other.
- A Preview release workflow that builds tester previews for Windows, Linux and Android and
  publishes them as GitHub pre-releases; the full release workflow now skips pre-releases.
- The Windows installer adds a Start menu entry and a desktop shortcut and lets you choose the
  install folder.

- A real business cycle. Output runs above or below its trend with momentum; good times and
  cheap money build up credit, and the more credit the likelier a bust, which leaves borrowers
  paying debt down for months. Inflation rises when the economy runs hot. Household demand,
  loan rates and the nominal drift of wages and import prices all follow the cycle. Booms and
  recessions now come from the economy instead of random cards.
- A central bank that meets every six weeks and moves its rate in quarter points toward its
  inflation target. Its chair has a stance from dovish to hawkish that tilts every decision;
  at the end of a four-year term the government reappoints the chair or names a new one. Each
  meeting records its decision and reason. A prime lending rate and a ten-year bond yield
  follow from the policy rate.
- Government and laws. Two parties, an election every four years from November 2000 decided by
  the economy, and a programme that takes effect a quarter after a change of government:
  corporate tax, a low-skill wage floor, the share at which a merger is reviewed, and union law.
- Difficulty: Easy ($8M, rivals never attack your markets), Standard ($5M) and Hard ($3M, every
  rival fights for share), a starting economy (as in 2000, calm, boom or downturn) and a custom
  starting capital.
- Three future scenarios shown on the scenario picker: Texas Oil Patch 1981, Silicon Valley
  1995 and Ruhr and Rhine 1991, with art for every scenario.
- An action catalogue in the engine describing every player action once, so every platform can
  list and offer all of them.

### Changed

- Pricing against the market now allows -50 to +50 percent (was -20 to +20). Prices still stay
  between half and twice the reference.
- Desktop opens at 1600 x 900 instead of a phone-shaped window, and the map is the first tab on
  Android and desktop.

## [1.5.0] - 2026-10-27

The whole world on a globe, scenarios, a Stats screen, tougher rivals and a new look. Saves from
1.4.0 do not load in 1.5.0: the engine now keeps five years of company history.

### Added

- A new 8-bit Corporate Warfare logo: a gold C beside a W drawn as a stock line that runs green
  to red and breaks out into an arrow. It is the app icon on iPhone, iPad, Mac, Android, Windows
  and Linux and leads the redesigned start screen, with a row of the new 8-bit sector icons.
- 8-bit icons for all fifteen sectors, shared by every platform.
- A speed control: pause, 1x, 2x and 4x (one tick is one week; 1x is a week a second).
- A Stats screen for every company, from the CEO Office: results by week, four-week period or
  year with revenue and profit charts, the income statement beside the period before, the balance
  sheet over time, market value, shares issued, free float, price to earnings, the share price
  and who owns it. The engine now keeps five years of each company's results.
- Scenarios on the start screen. A new career starts from a scenario card that shows the
  country, starting year, number of regions and the situation; Great Lakes, 2000 is the first.
- The whole world on the map. Zoomed out it is a globe you can spin; zooming in flattens it
  smoothly onto the scenario, where counties, roads and rivers fade in. Double-tap, or the
  globe button, flies between the two. Zoom buttons on every platform and the mouse wheel on
  desktop.
- Outside the scenario the world is greyed out but still mapped: every country, state and
  province border and the main highways, in grey, with the scenario in colour.

### Changed

- Buttons no longer flash while weeks process: a running week does not mark the app busy.
- The seed field is gone from the new-career screen; every career gets a random seed.
- Test runs no longer send anonymous market data.
- Rival companies fight harder. Cost leaders, consolidators and vultures undercut prices, move
  into markets you hold, review their plans every two weeks and can bid for your companies.
  A rival waits at least 26 weeks between raids on the same target.
- Corporate Warfare is presented as an economic sim, not a Great Lakes game. The start screen,
  store text and market labels no longer advertise the region; the Great Lakes is named only as
  the first scenario.
- A proper Settings page, opened from a gear on Portfolio, holds saving, analytics, saves and
  recovery, the walkthrough and the version; Portfolio is back to the player's money.
- On the map, Next week and the speed buttons fold into one time pill showing the current speed;
  tap it to open them. The "circles are your divisions" legend is gone.

### Fixed

- iPhone release builds failed at signing once the team reached Apple's cap on development
  certificates, because every CI run creates a new one on its fresh Mac. The release workflow
  now revokes the certificates earlier CI runs created through the API before it signs, and the
  iPhone archive is built without Mac Catalyst.

## [1.4.0] - 2026-10-26

### Added

- Android version, first build: the same Rust engine through uniffi's Kotlin bindings with a
  Compose interface shared with the coming Windows and Linux versions. A career can be started,
  continued from its autosave, played week by week or on auto-advance, and saved; the CEO Office
  shows the company, the quarter's profit breakdown, the pricing panel with postures and the
  divisions; Markets shows a region's board; Inbox answers decisions; Portfolio shows wealth, the
  cash outlook and the companies. The map is a region list for now. A new CI workflow builds
  the engine for Android, runs an engine smoke test through the Kotlin bindings and uploads a
  debug APK.
- The Android, Windows and Linux versions gain the drawn corridor map (pan and zoom, your
  divisions with plant counts, room to build and wage layers, every region's board on tap),
  building plants from a region with the full quote, and the Markets exchange: stocks with the
  corridor index and buy and sell orders, commodities with their movement, and region boards.
- Every GitHub release now carries a signed Android APK, the Windows installer, the Linux
  package and the Mac app, built by a new release workflow. Android, Windows and Linux take
  their version from the same workspace version as the iPhone app.
- Mac version: the iPhone app builds for the Mac through Mac Catalyst under the same App Store
  record, sandboxed, with the engine built for Apple silicon and Intel Macs.
- Windows and Linux versions, first build: the same Compose app in a desktop window, packaged as
  an MSI on Windows and a .deb on Linux by CI. Saves go to the usual per-user application data
  folder.
- Markets is now an exchange with three sections. Stocks lists every operating company with its
  share price, weekly move, market cap and a sparkline, under a market-cap weighted corridor
  index; sort by top movers, size or your holdings, and open a company for a price chart, P/E,
  fair value, free float, your position and a buy or sell order. Commodities lists every good's
  corridor price (the median ask of the companies that make it, or the import price where
  nobody does) with its weekly and quarterly move, a sparkline and supply against demand; open
  one for its chart, import and export quotes and, for your own goods, your pricing posture.
  Regions keeps each region's board.
- The engine keeps a year of weekly closing prices for every good and share.

### Fixed

- Company valuations used one quarter's EBITDA from week thirteen on instead of a year's, so
  every fair value fell to about a quarter of the rule (six times annual EBITDA) once a full
  quarter had closed. Opening share prices now reflect each company's expected plant earnings
  instead of the book floor alone, so shares no longer all climb in step at the weekly limit over
  the first quarter. Share prices show cents, and a P/E above 200 shows as n/m.

## [1.3.1] - 2026-10-26

### Added

- Pricing posture, from A House Divided. Every good a company makes can be priced
  automatically, at a step from 20 percent under to 20 percent over the market, or at a markup
  of 10 to 50 percent over the company's own cost per lot. A new Pricing panel in the CEO Office
  lists each good with its price, its profit per lot (green or red) and the share of last week's
  output that sold; tap one to change its posture or set an exact price. "Set your price" in
  Markets opens the same sheet.

### Changed

- Plants make money when run well. Twenty-one strategies earned under 20 percent of revenue at
  normal prices after wages, inputs, upkeep and depreciation (farms 6 to 9 percent, the truck
  carrier below zero, goods assembly 2 percent); their crews are trimmed so each now earns about
  17 to 24 percent. Output and market volumes are unchanged, and the released workers return to
  the regional labour pool. A guided career with no player action now ends its second year with
  about $1.4 million in company cash on average, up from about $1.0 million.
- Farms run seasonal crews: in the 80 percent yield quarters they keep 80 percent of the crew,
  so wages follow the harvest instead of staying fixed while output falls.
- Building a plant is paid in stages: the entry fee and construction service when work starts,
  the equipment when it is delivered. A company short of cash at delivery waits a week at a time
  instead of falling into arrears. The build quote shows what is due now and on delivery.

## [1.3.0] - 2026-10-26

### Added

- A corridor commodity exchange for goods. Every company's need for an input, in any region,
  meets every seller's stock in any region and the import offer of the buyer's own region,
  priced as delivered (asking price plus freight over the lane) and filled cheapest first, so
  domestic producers supply domestic plants and the outside market is the last resort. Buyers
  tied on one source share it in proportion. Exchange deliveries arrive within the week.
- Production planning from sell-through, for rivals and (automatically, until set by hand)
  the player's companies: more than four weeks of unsold stock cuts the target fifteen
  points down to thirty percent, under a week and a half of stock raises it back toward full;
  services follow sales against capacity. `SetAutoProduction` hands planning back.
- Anonymous market analytics: every five game weeks the app posts the engine's
  market-balance snapshot (per good: made, sold, imported, exported, held, median asking price
  against reference, household spend; corridor health; the player company's results) with a
  random install id to the Lakeside ops ingest. No names, account or device data. On by default
  with a switch under Portfolio, Settings; the privacy manifest declares Gameplay Content for
  Analytics, not linked, not tracking. The privacy audit allows network use only in the telemetry file and only to that endpoint, and rejects any other collected data type, SDK or device identifier.
- Automatic pricing for the player's companies: every good they make follows the same
  sell-through rule as rivals each week unless the player sets its price by hand; a price of
  zero hands it back.

### Changed

- Production is planned plant by plant. A firm's unsold stock in one good no longer cuts output
  at its other plants, and stock it keeps as inputs for its own plants is not counted as unsold.
- Interface overhaul from a design audit. Every main screen has a compact header with its action
  beside the title instead of a large title and empty space, and scrolled content ends at a hard
  edge under the tab bar instead of showing through it. CEO Office opens with a one-line identity,
  company cash and the quarter's profit grouped in one panel, and a breakdown of where the
  quarter's money went (revenue against inputs, wages, overheads, depreciation, interest and tax)
  with the biggest driver named. Markets shows one line per good with a signal (imported, tight,
  glut), sales and weeks of stock in words, filters for short supply, gluts and your own goods,
  and detail and pricing on tap. Inbox lists decisions first and only the news there is; a quiet
  week is one line. Portfolio leads with net worth and shows where company cash is heading.
  Saving and analytics moved to a Game panel. Step week and Play are now Next week and
  Auto-advance. The map's goal strip folded into the company panel, its legend is one line with
  detail on tap, and the HUD shows quarterly profit instead of last week's EBIT.
- The outside market quotes reference plus or minus 15 percent, up from 5, so domestic supply
  and demand set prices inside a real band.
- Freight costs $0.03 a lot per kilometre, down from $0.10, so goods can travel between
  regions at a fraction of their value.
- Pricing (rivals and automatic player pricing) sets one price per good from weekly
  sell-through against all stock held: more than four weeks of stock cuts 5 percent, selling
  out raises 2 percent, otherwise it holds, never above the cheapest import price.

### Fixed

- Mothballed plants can reopen. Mothballing now releases the whole workforce whether the player
  chooses it or an insurance catastrophe forces it; before, a catastrophe-mothballed plant kept
  paying full wages with no output and no way back, which bankrupted the corridor's only iron
  mine within months. Reopening costs 5 percent of the plant's capex and rehires through the
  labour market. Rivals reopen when the output pays and the corridor is importing it. Each plant
  row in the CEO office has Mothball and Reopen buttons.
- Supply contracts deliver only what the buyer can pay for in full, goods and freight together.
  Before, a buyer short of cash still received the whole week's goods and the unpaid part went
  onto its overdue bills while the seller was never paid for it. The rest now stays with the
  seller to sell on the exchange.
- Rival companies grow again. Their limit of six plants was never rescaled when 1.2.0 cut plants
  to a fifth of their size, so almost no rival could build after 1.2.0; the limit is now thirty.
  Cautious rivals also enter a market when the corridor imports at least a full plant's worth,
  and demand for goods is judged across the whole corridor, matching the commodity exchange. A
  rival now drills oil in the corridor, which had always imported all its fuel.
- Business purchases only cleared inside one region, so producers exported everything and
  buyers in other regions imported the same goods: the corridor barely traded with itself.
- Imports took a share of every order by attractiveness even when cheaper local stock sat
  unsold; goods now fill in merit order.
- Rival pricing compared a quarter's sales with current stock, so anything that sold at all
  ratcheted to its cap and anything that did not slid toward half price.
- Power dispatched to the grid and construction ordered for builds were not recorded as
  sales.
- Contract deliveries were not recorded as sales, so pricing, the market board and the AI saw
  contract sellers as selling nothing.

## [1.2.0] - 2026-10-26

Economic regions, sector divisions and corporate warfare. Saves from 1.1.0 do not load in this
release.

### Added

- 31 economic regions inside the eight states, built from whole counties joined to the
  nearest anchor metro in the same state, with Census 2000 populations and SAIPE 2000
  incomes. A region is the economic unit: its own labour pool, wages, household demand,
  land cost, goods markets and freight lanes. The state is the political layer: conditions,
  union law and taxes.
- State specializations: each state's two specialized sector types use 3 and 1.5 percent
  fewer inputs (for example West Virginia extraction and chemicals).
- Sector divisions, as in A House Divided: the first plant of a sector type in a region opens
  a division for a $100,000 entry fee with the founding plant at half price; later plants
  join it and run its strategy, and a retool moves the whole division.
- Market share and dominance per region and sector: expanding past half a market costs up to
  three times as much, softened when there are few rivals.
- Market raids: spend a marketing campaign against a rival's division in a market you both
  serve to take up to a fifth of its plants, bought at half book value. Odds follow the
  campaign's strength against the defender's; the defender keeps one plant; each market has
  a 13-week cooldown. Rivals raid too, including you.
- The map draws regions inside the states and shows only your divisions: one sector circle
  per owned sector type in a region, with a badge counting its plants.
- Region boards: the state's specializations, every sector's operators, leader and your
  share, raid options, room to build, conditions and plants. Market news in the Inbox.
- The build flow quotes the entry fee, founding discount, dominance surcharge and the input
  factor where the plant would sit.
- Board objectives: each quarter the board of your primary company sets one goal (a new
  region, a new state, an operating profit, a market share). Meeting it pays you a
  management bonus from the company, 2 percent of its quarter's operating profit and at
  least $25,000, moved from its cash. The goal shows over the map and in the CEO Office.
- An `expander` reference policy for sweeps: every twelve weeks it builds the plant whose
  three years of contribution at reference prices best repay its full cost, in any sector.
- The map pipeline is a committed script (`tools/map/build_map.sh`) and regions a committed
  generator (`tools/map/build_regions.py`).

### Changed

- The five-year score measures what you built over the opening position: growth of net
  worth (20 when flat, 100 at double) 45 percent, expansion (divisions and states beyond
  the first) 25 percent, market leadership 10 percent, resilience 10 percent and conduct 10
  percent. Control is still shown but no longer scored. Holding the starting company now
  scores about a third instead of matching active play.
- A plant is a fifth of its 1.1.0 size: output, inputs, crews, capex and land rent all
  divide by five, and seeded companies hold five times the plants, so the economy keeps its
  capacity. A farm plant costs $400,000 instead of $2,000,000 and opening a division with a
  founding plant about $300,000. Standard strategies keep their calibrated margins.
- Sprawl counts divisions, as in A House Divided's per-sector rule, instead of plant sites:
  adding plants to a division you already run never sprawls.
- Plants managed from outside the home region pay 2.5 percent more for inputs, outside the
  home state 5 percent.
- Services that reach customers statewide (software, telecom, advertising, research,
  maintenance, care, training, water, construction) clear across the state; goods, retail,
  leases and electricity clear in their region.
- Public works and outside gateway capacity are sized per state and split by region demand.
- Markets picks a region from a menu grouped by state; the CEO Office groups plants by
  division and retools whole divisions.

### Fixed

- Corporate tax was assessed on each rolling quarter's profit with no offset for losing
  quarters, so a seasonal business paid tax on its summers and was never credited for its
  winters. Losses now carry forward against later profit.
- `tools/design_check.py` held a copy of the farm worked example at the old plant size.
- The build preview always previewed the first region instead of the chosen one.
- Advertising split across media firms dropped the rounding remainder: the buyer paid more
  than the sellers received.
- A mine whose deposit was smaller than a week's output stranded a rounding remainder.

## [1.1.0] - 2026-10-26

Single-player A House Divided corporations on a real map of the Great Lakes and Ohio Valley.
Saves from 1.0.0 do not load in this release.

### Added

- Eight playable states (Illinois, Indiana, Kentucky, Michigan, New York, Ohio, Pennsylvania,
  West Virginia) with Census 2000 populations, rounded circa-2000 GDP, pay and union indices,
  and authored state conditions: power grid, roads, broadband, workforce skill, crime and cost
  of living. Freight distances come from real hub-to-hub distances.
- A real vector map bundled with the app (`apple/Resources/corridor-map.json`): state and
  county boundaries, the Great Lakes, rivers, interstates and cities, from public-domain US
  Census and Natural Earth data, with reproducible build scripts in `tools/map/`.
- A House Divided sector strategies: every sector type now offers three to five operating
  strategies for a 2000 start (for example Coal-fired, Gas Turbines, Nuclear and Renewables in
  energy, or Industrial, Precision and Sustainable farming), 53 in all, authored by
  `tools/content/build_sectors.py` so each strategy is a trade-off rather than a strictly
  better choice.
- Nine new goods so supply chains read like AHD's: coal, natural gas, timber, rare earth
  minerals, plastics, fertilizers, pharmaceuticals, building materials and vehicles.
- Sector focus: a primary and optional secondary sector type. On-focus plants use fewer
  inputs; off-focus plants pay a coordination overhead; changing focus has a four-week
  transition and an eight-week lock (`SetSectorFocus`).
- Logistics strength, built by a weekly logistics programme (`SetLogisticsBudget`), and a
  sprawl overhead beyond fifteen plants that logistics strength relieves.
- State conditions shape output (grid reliability, skill, broadband), freight cost (roads) and
  retail and property shrinkage (crime).
- Gateways record imports and exports, giving a public room-to-build signal.
- A map-first app: the real corridor map is the home screen, with pan and zoom, plant markers
  coloured by sector (your plants ringed in gold), and layers for your presence, room to build,
  wages and workforce skill. Tapping a state opens its board: conditions, the plants operating
  there and what it imports. On iPad the board docks beside the map.
- A House Divided style building: pick a sector type, compare its strategies (inputs, margin,
  capex, build time, staff, deposits, local imports) and confirm against the engine's preview.
- A CEO office: masthead, the week's key figures, sector focus with the change flow, logistics
  strength and programme, and every plant grouped by sector with utilisation, bottleneck and a
  retool flow.
- UI snapshots of the main screens on iPhone and iPad, rendered in CI for review.
- On a portrait phone the map frames the middle of the corridor at a readable size instead
  of fitting all eight states into a strip. City labels draw above plant markers with a
  halo, and plants fan out on the side away from the label. The map header keeps the
  company name on its own line when the figures do not fit beside it.
- Markets is a commodity board for the selected state: goods grouped by sector, last price
  against reference, weekly sales, local stock, gateway prices and import room.
- Corporation setup at founding: headquarters state, primary sector, a named founding strategy
  and an optional secondary sector, set at founding without the refocus transition.

- Release process: this changelog, the versioning and release procedure in
  `docs/RELEASING.md`, a pull request template, and a CI check that requires a changelog entry
  for code, content and tooling changes and keeps the workspace and iOS versions in step.

### Changed

- The app uses a dark cartographic look with a sector colour and symbol system in place of the
  light dashboard style; tabs are Map, CEO Office, Markets, Inbox and Portfolio.
- Playable regions are whole states instead of eleven authored economic areas; the thirty
  named rivals moved to states where their industries actually sit and run named strategies.
- Retooling switches a plant to another strategy of the same sector for a quarter of the new
  strategy's capex and a third of its build time (at least four weeks); a plant can no longer
  retool into a different sector.
- Every non-renewable extraction strategy now draws on a finite twenty-year deposit, as iron
  mining already did.
- Rival AI builds the best strategy of its sector in the state whose imports show room for it,
  judged over three years at public prices net of capex and financing, and retools plants stuck
  in glut toward strategies whose output is short.

### Fixed

- The outside economy settled through a $50 million account that a corridor export surplus
  emptied in about two years, after which gateways stopped buying and public works stopped
  paying, taking every exporter and construction firm with them. It now opens at $500
  million and draws at most one percent a week, so exports taper toward balanced trade
  instead of stopping. When short it buys only what it can pay for in full; before, a
  seller handed over a whole shipment for part of its price.
- Services, which have no import quote, stop at 15 percent over reference when rivals reprice.
- Only firms headquartered in a state could sell there: business, household and public-works
  sales and gateway exports all filtered on headquarters, so a plant built in another state
  could not sell its output. Sellers now only need stock in the state. Spot orders search
  every state where a producer holds the good.
- Business offers included a firm's own input stock, so rivals sold and then discounted the
  steel and plastics their plants needed. Offers now keep the plant's input cover back, as
  gateway exports already did.
- Liquidation wrote off the inventory account but left the physical stock in place.
- A shipment that a short-of-cash buyer paid only in part arrived carrying its full list
  value, more cost than the ledger recorded.
- Vehicle Assembly was priced for a 12 percent margin, below every other new good, and lost
  money on Michigan wages at gateway prices. Vehicles are now priced for 22 percent ($4,790).
- Rivals raised prices toward twice reference whenever the gateway bought their whole output.
  Prices now stop at the state's import price, above which local buyers import instead.
- Rerunning the sector content script duplicated the new goods.
- Every sale overwrote the week's unit sales for that good and state instead of adding to
  them, so a firm selling to households and then exporting recorded only the last fill.
- Rival pricing read the open sales week, which is empty between ticks, so rivals never
  repriced. It now reads the trailing thirteen weeks of closed sales.
- The market board counted only firms headquartered in a state, read the empty open week for
  sales, and showed reference price for every producer good. It now counts every firm's
  stock and sales where the goods sit, and quotes the lowest local ask, capped at the import
  price, for goods households do not buy.
- Negative compact amounts read "$-21K"; they now read "-$21K".
- "Washington,  D.C." lost its double space on the map.
- UI snapshots attach to the app's window scene; detached windows rendered blank, and the
  snapshot test now fails on a blank image.
- The map's zoom reset and board panel honour Reduce Motion.
- Choosing a state on Markets now reloads its prices instead of keeping the previous state's.
- Spot orders bought from the first out-of-state firm holding the good, which could strip a
  carrier of its own steel input; they now buy from the nearest producer.
- Favourable state conditions no longer push a plant beyond its rated capacity (they save
  inputs), and adverse ones cap the run rate before inputs and deposits, so a mine extracts
  exactly what it ships.
- Outside gateways were sized only to the corridor's input demand, so a coal field producing
  far more than local power plants burn could not reach the national market and failed in
  every career. Gateways now also absorb what the corridor's plants produce, at their
  discount.

## [1.0.0] - 2026-10-25

First complete engine release: every automated rules requirement closed with evidence, and a
second balance report over 860 careers.

### Added

- Takeover and antitrust fixtures with hand-computed escrow, fee, proration, squeeze-out and
  HHI arithmetic; lobbying, rival AI, event deck, score, liquidation, credit, governance and
  union fixtures.
- Real triggers for all 24 event cards, macro recessions, booms and fuel shocks from the macro
  stream, and tender cards addressed to the investor with their deal.
- Rival AI telemetry by archetype in the balance sweep, and diagnostic examples
  (`event_census`, `dissolution_census`, `firm_trace`).
- Passed board votes authorise large actions for thirteen weeks.

### Changed

- Antitrust review runs before any share or asset moves, and competition groups are judged at
  the ultimate controller.
- Rival strategic slots are scored and capped at four actions, use only public information,
  follow the rules' solvency order, and expand only into observed demand.
- Missed loan principal is carried as arrears owed to the same lender.

### Fixed

- Tender payouts could exceed escrow, and a player's tender created money.
- A shell subsidiary could bypass competition review; remedies lacked an authority check.
- Fourteen event cards could never open; card handlers deleted goods in transit, touched other
  firms' shipments, cancelled healthy contracts and capped capacity permanently.
- A player choice could veto a recession; macro regimes never fired.
- Rival takeovers never settled, a token player stake froze a rival's AI, and seasonal farms
  idled into insolvency (every farm failed within five years).
- Liquidation minted proceeds, never paid lenders and left dissolved firms with cash and live
  contracts.
- Missed principal was counted twice; board votes had no effect; retooled plants never returned
  to service.
- `AcceptLoanQuote` let a borrower name its own rate, term and size.
- Score control counted passive stakes and double-counted subsidiaries; conduct charged the
  player for rivals' breaches.

## [0.1.0] - 2026-10-25

Foundation, pull requests #8 to #69.

### Added

- Deterministic Rust engine: checked money and quantities, ledger, commands, session, replay
  and versioned saves; weekly economy with labour, production, utilities, markets, freight,
  contracts and gateways; ownership, boards, exchange, issuance, dividends, buybacks and IPOs;
  credit, bonds, banking and insurance; unions, lobbying, insolvency; research and brand.
- Rival AI, event deck, five-year score with continue, and the CLI (`doctor`, `run`,
  `diagnose`, `report`, `sweep`, `replay`).
- SwiftUI phone app over the engine with onboarding, save recovery and release workflows.

[Unreleased]: https://github.com/lakesidegamedev/corporate-warfare/compare/v2.0.2...HEAD
[2.0.2]: https://github.com/lakesidegamedev/corporate-warfare/compare/v2.0.1...v2.0.2
[2.0.1]: https://github.com/lakesidegamedev/corporate-warfare/compare/v2.0.0...v2.0.1
[2.0.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.9.0...v2.0.0
[1.9.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.8.0...v1.9.0
[1.8.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.7.1...v1.8.0
[1.7.1]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.7.0...v1.7.1
[1.7.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.6.1...v1.7.0
[1.6.1]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.6.0...v1.6.1
[1.6.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.5.0...v1.6.0
[1.5.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.4.0...v1.5.0
[1.4.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.3.1...v1.4.0
[1.3.1]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.3.0...v1.3.1
[1.3.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/lakesidegamedev/corporate-warfare/compare/v0.1.0...v1.0.0
[0.1.0]: https://github.com/lakesidegamedev/corporate-warfare/releases/tag/v0.1.0
