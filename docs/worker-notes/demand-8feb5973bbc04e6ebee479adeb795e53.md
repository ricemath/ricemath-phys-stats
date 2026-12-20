Release synchronization: the base still has version 0.1.1 and the root publication guard.
Apply only the requested release metadata, version checks, and release-note edits.
Preserve historical versions and publication guards in other manifests.
Validate the exact diff, then run the repository gate without publishing.
Applied requested edits and reviewed the diff; initial version assertion failed as expected, and release assertions now pass. Full gate is running; prerequisite, release metadata, version consistency, fixture, spec, page, and format checks passed.
