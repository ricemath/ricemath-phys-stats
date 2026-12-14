I will inspect the Perl loader, distribution tests, and gate before changing them.
I will test library discovery and strict metadata, then make the tarball tests standalone.
I will keep the native dependency optional for bare CPAN test hosts and run the project gate.
The existing loader uses a legacy environment variable in FFI.pm; I will preserve it as an alias. The new smoke test now checks strict versions and discovery order before implementation.
