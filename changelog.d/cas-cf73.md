### Fixed — Releases

- **A published release epic closes over its approved report children** — Was: a closed no-code report or research child that no cut had bound held the epic with `RELEASE_PARENT_MEMBER_HELD`, and no command could bind it after publication. Now: the epic counts that child once its own current report holds an approved independent verdict, leaves the sealed release inventory untouched, and an unreviewed report still holds it.
