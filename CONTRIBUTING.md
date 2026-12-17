# Contributing

Thanks for making 30 Builds better. Small, focused pull requests merge fastest.

## Ways to help

- Fix a typo or unclear sentence, English or Vietnamese.
- Add a test case to an exercise, especially boundary and edge cases.
- Improve a hint, an error explanation, or the glossary.
- Translate a lesson section. Keep English and Vietnamese in sync.
- Report a bug with the issue templates.

## Ground rules

- Every code snippet must compile. Run `python3 scripts/verify.py` before
  opening a pull request; CI runs the same checks on three operating systems.
- Exercises stay `todo!()` on `main`; solutions belong on the `solutions`
  branch only.
- Each lesson keeps its structure: goal, idea, contrast table, Toolbox step,
  grading criteria, stuck section, two hint tiers, read more.
- No copied text from The Rust Book or other courses. Link to them instead.
- Be kind. The [Code of Conduct](CODE_OF_CONDUCT.md) applies everywhere.

## Lesson checklist for new days

- [ ] 3 to 5 exercises, each with at least 3 test cases
- [ ] Runnable examples covered by tests
- [ ] Grading criteria, common errors, two hint tiers
- [ ] Read more links to official docs
- [ ] English and Vietnamese both complete
- [ ] `python3 scripts/verify.py` green

## Translation process

English and Vietnamese ship together in every lesson file. New languages
are welcome under `translations/<lang>/`, mirroring the day structure.

- Record the source version at the top of each translated file:
  `Translated from commit <sha> on <date>.`
- Translate the whole lesson, including hints and error sections.
  Keep code, commands, and test names unchanged.
- Use the [Glossary](GLOSSARY.md) terms; propose new terms in the same PR.
- When the source lesson changes, maintainers open an issue tagged
  `translation-stale` naming the commit, so translations never rot silently.

## Contribution ladder

Four rungs, each with a clear next step. Climb at your pace.

1. **Learner.** Fork, finish days, post progress, ask and answer in
   Discussions. First contribution: report one confusing sentence.
2. **Contributor.** Fix typos, add test cases, improve hints and error
   explanations, translate a lesson section. Small PRs merge fastest.
3. **Reviewer.** Review lesson PRs for technical accuracy and bilingual
   sync, triage issues, welcome new learners in Discussions.
4. **Maintainer.** Own a lesson block or a language, run the verify gate,
   staff support coverage, and cut releases with changelog and errata.

Promotion is by sustained, kind, correct work, reviewed in public.
No rung requires permission to start the one below it.
