### Fixed — Factory

- **Spawn refuses a route whose receiver is gone** — Was: spawning a staffed or parked task whose accepted route pointed at a supervisor last seen days earlier echoed the old route as if it were live, and nothing was staffed. Now: the spawn is refused with the receiver's name and the age of its last presence, and the route is kept; an unclaimed task still releases the route and stays local.
