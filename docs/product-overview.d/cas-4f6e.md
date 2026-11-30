## Core Concepts

An armed merge retry follows the checks that govern the parked delivery. After those checks pass, Cassy lands the exact parked commit or sends it to the configured merge queue. If the parked source cannot be verified or the merge cannot land, Cassy gives the supervisor one recovery notice for that commit.
