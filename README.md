A reimagining of pong in 3D, multiplayer, and playable through a browser with web assembly.

## Install

Requirements:

- rustup and cargo
- matchbox_server (for local use, $ cargo install matchbox_server)
- clone the repository

## Run

- Start the matchbox server ($ matchbox_server)
- Run the code (in the cloned repository, $ cargo run)
- open a webgpu compatible web browser and go to http://127.0.0.1:1334/


## Known issues

- The game requires a publically accessible matchbox server to be usable in multiplayer in order to establish the initial connection. This can be a bit inconvenient and was not setup here as this is mostly a learning project. See https://johanhelsing.studio/posts/deploying-matchbox/ for more details on this topic.
- Tested of firefox, known issues with other browsers such as librewolf
- Occasionally the game will desync between players
