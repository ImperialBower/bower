# Appendix: back matter

Nobody wrote these indices by hand. Bower builds them from the same plan that
builds the repository, so they cannot drift from it. Each row links to the
place in the book where its step happens.

## Failures

Every step this book says will fail, and how. A `compile_fail` step does not
build. A `test_fail` step builds, but its tests fail. `bower verify` checks
both claims.

<!-- bower index="failures" -->

## Steps

Every commit in `hello-playbook`, in order. These are the same tags
`STEPS.md` lists in the repository.

<!-- bower index="steps" -->

## Files

Every file the book wrote, and each step that created, changed, or deleted
it. A step that wrote a file without changing its contents is not listed.

<!-- bower index="files" -->
