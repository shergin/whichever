# A typo in a field's trait is a sentence

Status: accepted, 2026-12-03. Completes
[A field's trait may be a partial block's](a-fields-trait-may-be-a-partial-blocks.md)
and supersedes one clause of it, that a field's mark no home claims is not
reported: a mark a typo away from a home's trait that no field names is a
sentence. Serves rule 4 of the [vision](../vision.md), a limit is one
sentence on the item. Reopen if a surveyed project has a partial block's
trait a typo away from a trait its bare field takes and finds the path in
front a burden, or if rustc lets one expansion see another, which would let
the struct tell a block's trait from a typo.

## Context

The completed record let a field name a trait whichever home implements
it, and the struct does not see its partial blocks, so a field's mark that
no home claims was taken for a block's and not reported. It was to be
reopened "if a surveyed project loses a field's mark to a spelling the
sentence below does not catch".

rsynko did. In the survey of 2026-12-02 its `LawEnv` sends 64 traits to
seven fields, named on the fields in packed lists, and the bare field takes
the rest. `#[dispatch(YoutubeUrAlg, ..)] youtube: Youtube`, beside an
attribute that names `YoutubeUrlAlg`, compiled: the trait went to the bare
`manager`, and the first error was at a use, "`ManagerState:
YoutubeUrlAlg` is not satisfied". A typo on a field marked for a partial
block's trait did the same, and one on the field of a trait with a
supertrait drew rustc's error about the supertrait's bound, far from the
typo. ambassador's misspelt `target = "catalgo"` is one error at the
string, so this was the largest regression the survey found in the swap.

## Decision

A home whose trait no field names, on a struct of more than one field,
looks for a field whose trait the struct's attributes do not name and is a
typo of the home's: the same path in front, the same generic arguments or
none on one side, and a last name the crate's `closest` takes for the
home's, one edit away, or two between names of five letters or more. That
mark gets one sentence, on the mark, asking whether the home's trait was
meant, at either home, the struct's attribute or a partial block. The impl
is written for that field, as for one name spelled two ways, so the
sentence stands alone. A struct of one field is not asked: its field takes
every trait, so a typo there sends nothing elsewhere.

The sentence is a guess about what the struct cannot see. A partial
block's trait a typo away from a trait the bare field takes, `Decoder`
beside `Encoder`, is taken for a typo of it. That is a limit, and the
sentence names the way around: the block's trait written with a path in
front, `self::Decoder`, on the field and in the block's header, which a
typo of `Encoder` does not have.

## Evidence

- rsynko at `30711ba`, the survey of `ambassador`'s dependents of
  2026-12-02: three probes, a typo on a field the struct's attribute
  sends a trait to, on one a partial block does, and on a supertrait's.
- `tests/ui/`: `struct_trait_misspelt_on_a_field`,
  `block_trait_misspelt_on_a_field` and, for the limit,
  `block_trait_a_typo_from_the_bare_fields`; `tests/behaviour/`,
  `per_trait_fields`, the way around.

## Not chosen

- A sentence only where the home's trait would go to no field: rsynko's
  went to the bare field, which is the silent case.
- Typos across paths, `Catalg` against `traits::Catalog`: then no spelling
  would tell a block's trait from a typo, and the limit would have no way
  around.
- Resolving the mark's path in the struct's module, so that rustc says
  "cannot find trait": the completed record did not choose it, since a
  block may live where the trait is in scope and the struct's module is
  not one.
- A line in `docs/limits.md` and no sentence: the reroute stays silent
  where ambassador's is one error.
