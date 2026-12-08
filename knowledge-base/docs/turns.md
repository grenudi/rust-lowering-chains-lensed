<!-- Generated from data/ by tad. Do not edit by hand. -->

# Turns

<a id="2026-12-08-091450"></a>
### 2026-12-08-091450

At
: 2026-12-08T09:14:50+01:00

By
: author

Text
: lets make a new one, to keep it simple. rust-lowering-chains-lensed

About
: repository


<a id="2026-12-08-122815"></a>
### 2026-12-08-122815

At
: 2026-12-08T12:28:15.713Z

By
: author

Text
: does it makes sense to have that part of the rust-analyzer responsible for ast trees forked in as a git submodule synced with gitrhizoid ? with automated tracking. with our changes being a topic,tag. so that we can have control of the source for the experiments and be able to alter code directly and see highlights right away during coding , navigate to defenitions from ide and so on. so that it really is part of one project space

About
: ra-fork


<a id="2026-12-08-123418"></a>
### 2026-12-08-123418

At
: 2026-12-08T12:34:18.404Z

By
: author

Text
: yes, lets start it underneeth a proper owner of the experiments lane coordinator for rust-lowering-chains-lensed

About
: ra-fork

After
: 2026-12-08-122815


<a id="2026-12-08-123756"></a>
### 2026-12-08-123756

At
: 2026-12-08T12:37:56.952Z

By
: author

Text
: i said submodule but there are some other git machinery that was explored and chosen as best for it in gitrhizoid own resoning docs somewhere, makes sense to check if they are still there

About
: ra-fork-submodule

After
: 2026-12-08-123418
