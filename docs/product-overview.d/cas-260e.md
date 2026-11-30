## Factory reliability and managed updates

Factory-lane Rust validation compiles the delivery's impact selection once into a nextest archive on a trusted `cas-lane-light` runner. Up to four test shards on those runners then run own tests and the wider ring together from that archive, so own tests no longer finish before the ring starts. A workspace plan's shards run own tests only; the train's full set owns the rest. Each shard attributes its own failures at the delivery's base.
