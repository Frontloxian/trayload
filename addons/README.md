# Trayload addons

Addons are small data files (`addon.json`). Nothing in an addon runs on your PC.

- `official/` holds the addons made by the Trayload project. They are **optional downloads** from the docs site (https://frontloxian.github.io/trayload/downloads.html). Trayload itself ships with no addons.
- `community/` holds addons made by other people. Anyone can add one with a pull request (one `.json` file, see the guide at https://frontloxian.github.io/trayload/addons.html). Every file is checked by `cargo test`, and it must follow the same rules Trayload enforces when it adds an addon.

To use one: download the `.json` file, then in Trayload open **Settings > Addons > Add addon file…**
