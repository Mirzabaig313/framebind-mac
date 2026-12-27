# Milestone 1a: backend version check and delta sync (implementation plan)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `framebind/docs/decisions.md` ([D-OSS-14](../../../framebind/docs/decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let a mobile client (a) refuse to overwrite an item that changed on another device, and (b) catch up after being offline by asking only for what changed or was deleted, without changing anything for existing clients.

**Architecture:** Two additive, optional API features. `PUT` on notes, prompts, links and vault accepts `expectedVersion`; the save is conditioned on it and answers `409 VERSION_CONFLICT` on mismatch. List routes accept `updatedSince` + `sinceId` (a keyset cursor), and a new deletion log (`DeletionRecord`, 90-day TTL) is written by every delete path and read through `GET /api/sync/deletions`. Shared pieces live in `platform/` (no module imports); each content module calls them.

**Tech Stack:** Hono, Mongoose, MongoDB, Vitest with `mongodb-memory-server` (existing pattern: `modules/notes/__tests__/notesList.ids.test.ts`).

**Spec:** `mobile/docs/specs/2026-11-09-rust-native-clients-design.md` §6.6–6.7. Protocol background: `mobile/docs/specs/2026-11-09-rust-core-api-protocol.md` (§4, §5, §7).

## Global Constraints

- Backward compatible: a request without the new fields behaves exactly as today, response fields are only added, never renamed or removed. The website and extension are not changed by this plan.
- `expectedVersion`: optional integer ≥ 1 in the JSON body of `PUT /api/notes/:id`, `PUT /api/ai-prompts/:id`, `PUT /api/links/:id`, `PUT /api/vault/:id`. Mismatch → `409 {"error":"Item changed on another device","code":"VERSION_CONFLICT","current":<item as the GET/list routes return it>}`. Missing item or foreign owner → the existing 404.
- Vault items: `metadata.version` (Number, default 1). A stored item without it counts as 1. Every vault `PUT` sets it to `(stored ?? 1) + 1`.
- Delta query on `GET /api/notes`, `/api/vault`, `/api/ai-prompts`, `/api/links`: `updatedSince` (ISO-8601 with `Z`, given once) and optional `sinceId` (24-hex, given once, only with `updatedSince`). Filter `updatedAt > t OR (updatedAt == t AND _id > sinceId)`; sort `updatedAt asc, _id asc`; existing `limit` maximums; `skip` ignored when `updatedSince` is present; other filters (`folderId`, `tags`, `search`, `ids`) rejected with 400 when combined with `updatedSince`. Response adds `serverTime` (ISO, taken before the query runs). Without `updatedSince`, the route is unchanged except for the added `serverTime`.
- Index `{userId: 1, updatedAt: 1, _id: 1}` named `user_<collection>_delta` on `notes`, `vaultitems`, `aiprompts`, `links`, created where the other indexes are (`modules/sync/MongoServiceManager.ts` `createDatabaseIndexes`).
- `DeletionRecord` (`deletionrecords`): `{userId: ObjectId, collection: 'notes'|'vaultitems'|'aiprompts'|'links', entityId: ObjectId | null, kind: 'delete'|'reset', deletedAt: Date}`. `kind: 'reset'` (with `entityId: null`) means "every item of this collection that existed before `deletedAt` is gone". Indexes `{userId: 1, deletedAt: 1, _id: 1}` and TTL `{deletedAt: 1}` with `expireAfterSeconds = 90 * 24 * 3600`. Never holds titles, content or anything but ids.
- Write order: delete first, then record. A failed record write is logged through the central error handler path (the request still fails with 500, as any other server error). Clients run a full list walk at least weekly as a safety net (spec §6.6).
- `GET /api/sync/deletions?since=<ISO>&limit=<1..1000, default 500>`: authenticated, gated like the other data routes (approved device), validated, scoped to the token's user. Returns `{deletions:[{collection, entityId, kind, deletedAt}], hasMore, serverTime, resyncRequired}`; oldest first. `resyncRequired` is true when `since` is older than `now − 90 days`, or when a `reset` record newer than `since` exists for any collection (the client walks those collections fully; the response still lists records).
- Layering (CLAUDE.md §8): shared code in `src/platform/` never imports a module; modules import other modules only through their `index.ts`; the oxlint override allowlist must not grow. Run `bun x tsc --noEmit`, `bun run lint:check` (or `bun lint` in `backend/`), `bun fmt --check`, and `bun run test` from `backend/`.
- Every new behaviour has rejection tests: wrong user, malformed input, repeated query params, conflict.
- No commits; each task ends by listing changed files.

## Review Focus

1. **A conditional save that is not atomic:** two concurrent PUTs with the same `expectedVersion` must produce one 200 and one 409, never two 200s. Test `concurrent_updates_with_same_expected_version_yield_one_conflict` in Task 1.
2. **Equal `updatedAt` across a page boundary** (bulk operations stamp many items with the same time): paging with `(updatedSince, sinceId)` must neither skip nor repeat items. Test `delta_pages_through_identical_timestamps` in Task 3.
3. **A delete path that forgets its record:** bulk deletes, legacy reset, key reset and account deletion. Test per path in Task 4, plus a grep-based test that fails if a new `deleteOne`/`deleteMany` on the four models appears outside the audited list.
4. **Clock and precision:** `updatedSince` must round-trip millisecond ISO strings exactly as the server returns `updatedAt`; non-`Z` or malformed times are 400. Test in Task 3.
5. **Information leak across users:** deletions and delta lists only ever return the caller's rows. Wrong-user tests in Tasks 3 and 5.

---

### Task 1: `expectedVersion` on note updates (shared helper + notes)

**Files:**
- Create: `backend/src/platform/db/versionedSave.ts`, `backend/src/platform/validation/expectedVersion.ts`
- Modify: `backend/src/modules/notes/notes.routes.ts` (PUT handler, ~253-367)
- Test: `backend/src/modules/notes/__tests__/notes.expectedVersion.test.ts`, `backend/src/platform/db/__tests__/versionedSave.test.ts`

**Interfaces:**
- Produces:
  - `expectedVersionRule(): Rule` — body field `expectedVersion`, optional, integer ≥ 1 (reject strings, floats, 0, negatives, booleans).
  - `readExpectedVersion(body: unknown): number | undefined`.
  - `saveIfVersion<T extends Document>(doc: T, expectedVersion: number | undefined, storedVersion: number): Promise<'saved' | 'conflict'>` — when `expectedVersion` is undefined, plain `doc.save()`; otherwise compare first (`!==` → `'conflict'` without writing) and then save with the stored version as an extra filter condition so a concurrent writer cannot slip in (Mongoose `doc.$where({ 'metadata.version': storedVersion })` before `save()`, mapping `DocumentNotFoundError` to `'conflict'`; if the project's Mongoose version lacks `doc.$where`, use `Model.updateOne({_id, userId, 'metadata.version': storedVersion}, …)` and document why). A stored version of `undefined` (legacy vault) is matched as "missing or 1".
  - `versionConflict(c: Context, current: unknown): Response` — the 409 body from Global Constraints.

- [ ] **Step 1: Write the failing tests** (notes, real HTTP against in-memory Mongo, same setup as `notesList.ids.test.ts`):
  - `put_without_expected_version_is_last_writer_wins` (as today; version increments by 1)
  - `put_with_matching_expected_version_succeeds_and_increments`
  - `put_with_stale_expected_version_returns_409_with_current_note` (body `code === 'VERSION_CONFLICT'`, `current._id`, `current.metadata.version` is the stored one, note unchanged in the DB)
  - `concurrent_updates_with_same_expected_version_yield_one_conflict` (two PUTs in `Promise.all` → statuses sorted `[200, 409]`)
  - `expected_version_rejects_bad_types` (`"2"`, `1.5`, `0`, `-1`, `true` → 400)
  - `expected_version_on_foreign_note_is_404`
- [ ] **Step 2: Run** `bun run test -- notes.expectedVersion versionedSave` from `backend/`. Expected: FAIL.
- [ ] **Step 3: Implement** the helpers and wire them into the notes PUT handler (validation rule added to the route's rules; the version comparison uses `note.metadata.version` as read).
- [ ] **Step 4: Run** the tests, then `bun x tsc --noEmit` and lint. Expected: PASS, clean.
- [ ] **Step 5: List changed files.**

---

### Task 2: `expectedVersion` on prompts, links and vault; vault version

**Files:**
- Modify: `backend/src/modules/prompts/aiPrompts.routes.ts` (PUT ~300-421), `backend/src/modules/links/links.routes.ts` (PUT ~402-540), `backend/src/modules/vault/vault.routes.ts` (PUT ~240-358), `backend/src/modules/vault/VaultItem.model.ts` (`metadata.version`)
- Test: `backend/src/modules/prompts/__tests__/prompts.expectedVersion.test.ts`, `backend/src/modules/links/__tests__/links.expectedVersion.test.ts`, `backend/src/modules/vault/__tests__/vault.expectedVersion.test.ts`

**Interfaces:**
- Consumes: `expectedVersionRule`, `readExpectedVersion`, `saveIfVersion`, `versionConflict` (Task 1).
- Produces: vault responses include `metadata.version` once an item has been updated or created after this change; the vault PUT sets `metadata.version = (stored ?? 1) + 1`.

- [ ] **Step 1: Write the failing tests**, for each of prompts, links, vault: matching → 200 and version + 1; stale → 409 with `current`; no field → last-writer-wins; bad types → 400; foreign → 404. Vault extras: `legacy_vault_item_without_version_counts_as_1` (insert raw doc without `metadata.version`; PUT with `expectedVersion: 1` → 200 and stored version 2; with `2` → 409), `vault_create_sets_version_1`. Links extra: a stale PUT that would also be a duplicate URL returns 409 (the version check runs before the duplicate check) — decide by reading the handler and assert the chosen order.
- [ ] **Step 2: Run** them. Expected: FAIL.
- [ ] **Step 3: Implement.** Prompts and links already increment `metadata.version`; vault adds the field to the schema (`{ type: Number, default: 1 }` inside `metadata`) and increments it in the PUT handler.
- [ ] **Step 4: Run** the three test files plus the existing `vaultRoutes.test.ts`, `vault.inputTypes.test.ts` and the prompts/links route tests, then `tsc` and lint. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 3: Delta query on the four list routes

**Files:**
- Create: `backend/src/platform/validation/deltaQuery.ts`, `backend/src/platform/db/deltaQuery.ts`
- Modify: list handlers in `notes.routes.ts` (~32-111), `vault.routes.ts` (~18-99), `aiPrompts.routes.ts` (~28-133), `links.routes.ts` (~38-143); `modules/sync/MongoServiceManager.ts` (`createDatabaseIndexes`: the four `user_<collection>_delta` indexes)
- Test: `backend/src/platform/db/__tests__/deltaQuery.test.ts`, `backend/src/modules/notes/__tests__/notesList.delta.test.ts`, and one delta test each in vault, prompts, links `__tests__/` (`<name>List.delta.test.ts`)

**Interfaces:**
- Produces:
  - `deltaQueryRules(): Rule[]` — `updatedSince` (single value, strict ISO-8601 ending in `Z`, parses to a valid Date, round-trips through `toISOString()`), `sinceId` (single value, 24-hex, allowed only with `updatedSince`), and a rule rejecting `updatedSince` combined with `folderId`, `tags`, `search`, `ids` or any of the route's other filters.
  - `readDelta(rawQuery: unknown): { since: Date; sinceId?: ObjectId } | undefined`.
  - `deltaFilter(userId: ObjectId | string, delta: {since: Date; sinceId?: ObjectId}): FilterQuery` and `DELTA_SORT = { updatedAt: 1, _id: 1 }`.
- The list response gains `serverTime: string` (always, computed before the query). In delta mode `pagination.total` is the count of matching items (same semantics), `skip` is ignored, `hasMore` is `items.length === limit` or count-based — pick one and assert it.

- [ ] **Step 1: Write the failing tests:**
  - unit: `delta_filter_orders_by_updated_at_then_id`, `rules_reject_non_z_times_and_repeats_and_mixed_filters`
  - notes: `delta_returns_only_items_changed_after_cursor`, `delta_pages_through_identical_timestamps` (insert 7 notes with the same `updatedAt`, `limit=3`, walk with the last item's `(updatedAt, _id)` → exactly 7 distinct ids, no repeats), `delta_never_returns_other_users_items`, `list_without_delta_is_unchanged_but_has_server_time`, `server_time_is_not_after_response_items` (every returned `updatedAt` ≤ … — assert `serverTime` ≥ the max `updatedAt` returned)
  - vault/prompts/links: one `delta_returns_only_changed_items` + one wrong-user test each
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement** helpers, wire them into the four handlers (delta branch uses `deltaFilter`, `DELTA_SORT`, the route's existing `limit` max and `.lean()` / `.select()` as the handler already does), add the indexes.
- [ ] **Step 4: Run** the new tests and the existing list tests (`notesList.ids.test.ts`, `notesList.parallel.test.ts`, `vaultList.parallel.test.ts`, prompts/links list tests). Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 4: Deletion records written by every delete path

**Files:**
- Create: `backend/src/platform/db/deletionLog.ts` (model + writers + TTL constant)
- Modify (audited delete paths):
  - notes: `notes.routes.ts` single delete (~386) and bulk delete (~463); `NoteManager.ts:358` (`findByIdAndDelete`; find its callers, e.g. `ImportService`, and record there or in the manager); `notes.userData.ts` (key-reset participant `deleteMany(... createdAtOrBefore(claimedAt))` → `reset` record; account deletion → remove the user's records, see Task 5)
  - prompts: `aiPrompts.routes.ts:441`; `prompts.userData.ts` key-reset path → `reset`
  - links: `links.routes.ts:560` single, `:778` bulk
  - vault: `vault.routes.ts:378`; `vault.userData.ts` key-reset path → `reset`
  - legacy account reset: `modules/identity/devices/deviceAuthorization.routes.ts:269-271` (`deleteAllNotesForUser`, `deleteAllVaultItemsForUser`) → `reset` records for `notes` and `vaultitems` (the identity module reaches the log through `platform/`, no new module import)
- Test: `backend/src/platform/db/__tests__/deletionLog.test.ts`, `backend/src/modules/notes/__tests__/notes.deletionRecords.test.ts`, `backend/src/modules/links/__tests__/links.deletionRecords.test.ts`, one each for prompts and vault, `backend/src/platform/db/__tests__/deletePaths.audit.test.ts`

**Interfaces:**
- Produces:
  - `DELETION_RECORD_TTL_SECONDS = 90 * 24 * 3600`
  - `type DeletableCollection = 'notes' | 'vaultitems' | 'aiprompts' | 'links'`
  - `recordDeletions(userId: Id, collection: DeletableCollection, entityIds: Id[]): Promise<void>` (one `insertMany`; no-op for an empty list)
  - `recordReset(userId: Id, collection: DeletableCollection): Promise<void>`
  - `DeletionRecord` Mongoose model, collection `deletionrecords`, with the two indexes from Global Constraints declared on the schema and also created in `MongoServiceManager.createDatabaseIndexes`.
- Bulk deletes record exactly the ids actually deleted (read the matching ids first, delete with the same filter, record those ids).

- [ ] **Step 1: Write the failing tests:** single delete records one row with `kind:'delete'` and the right collection; bulk delete records exactly the deleted ids (not foreign ids passed in); a 404 delete records nothing; key-reset and legacy reset write one `reset` row per affected collection; record rows contain only the schema fields (assert keys). `deletePaths.audit.test.ts`: scan `src/modules/{notes,prompts,links,vault}` and `src/modules/identity/devices` for `deleteOne(`, `deleteMany(`, `findOneAndDelete(`, `findByIdAndDelete(` on `Note`, `AIPrompt`, `Link`, `VaultItem` (and the `note`/`aiPrompt`/`link`/`vaultItem` document variables) and fail if a call site is not in an explicit allowlist of audited `file:function` pairs; the allowlist lives in the test with a comment saying a new delete path must record its deletion.
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement** `deletionLog.ts` and call it after each audited delete.
- [ ] **Step 4: Run** the new tests and the existing delete-related suites (`folderDelete.contents.test.ts`, vault/prompts/links route tests, identity reset tests). Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 5: `GET /api/sync/deletions`, account deletion, documentation

**Files:**
- Create: `backend/src/modules/sync/deletions.routes.ts`
- Modify: `backend/src/modules/sync/index.ts` (export the routes), the app composition where data routes are mounted (`verified()` wrapper in the Hono app; find it next to the other `/api/...` mounts), `backend/src/modules/sync/sync.userData.ts` (also delete `deletionrecords` for the user; add the collection name to `collections`), `docs/API_REFERENCE.md` (document `expectedVersion`/409, the delta query, `/api/sync/deletions`, and correct the WebSocket section: host `api.mementosite.me`, path `/socket.io/`, token in the handshake `auth.token`, only `sync_update` events; see the API research §9), `docs/SECURITY.md` (one line under the data-retention or plaintext-metadata section: deletion records keep item ids and deletion times for 90 days, no content)
- Test: `backend/src/modules/sync/__tests__/deletions.routes.test.ts`, extend the existing account-deletion test (`modules/identity/__tests__/AccountDeletionService.test.ts` or `usersDeleteAccount.test.ts`) to assert deletion records are removed

**Interfaces:**
- Consumes: `DeletionRecord`, `DELETION_RECORD_TTL_SECONDS` (Task 4).
- Produces: route as in Global Constraints. Rules: `since` required, single, strict ISO `Z` (reuse the Task 3 validator); `limit` via `pageQueryRules(1000)`, default 500. Paging: oldest first by `(deletedAt, _id)`; `hasMore` when more rows exist; the client continues with `since` = last `deletedAt` (records with equal `deletedAt` — document that the client must de-duplicate by `entityId`, or add `sinceId` the same way as Task 3; prefer adding `sinceId` for symmetry).

- [ ] **Step 1: Write the failing tests:** `returns_only_callers_deletions_oldest_first`, `pages_with_since_and_since_id_without_gaps`, `resync_required_when_since_older_than_90_days`, `resync_required_when_reset_after_since`, `rejects_missing_or_malformed_since_and_repeats`, `unapproved_device_gets_403_device_approval_required` (follow how other data routes are tested for the gate), `unauthenticated_is_401`, `account_deletion_removes_deletion_records`.
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement** the route, mount it with the same gate as the content routes, extend the user-data owner, write the docs.
- [ ] **Step 4: Run** `bun run test`, `bun x tsc --noEmit`, lint and `bun fmt --check` for the whole backend. Expected: all green; the oxlint override list did not grow.
- [ ] **Step 5: Exercise it for real:** start the backend locally (`bun run dev` with the local `.env`), sign in a test user with the existing test helpers or a seeded account, then with `curl`: create a note, update it with the right and a stale `expectedVersion` (200, 409), list with `updatedSince`, delete it, read `/api/sync/deletions`. Record the commands and responses (no tokens) in the report. Stop the server and remove anything the run created.
- [ ] **Step 6: List changed files.**

---

## Execution notes (2026-11-10)

All 5 tasks built and reviewed; whole-milestone review → one fix wave → re-review clean. Full backend suite 3883/3884 (the one failure is the known Mailgun retry flake, passes alone). Live-exercised against a throwaway local replica set (never the shared Atlas dev database).

### Decisions taken during execution

- M1a and M1b run in parallel (different surfaces: backend vs mobile/website test+script); never two implementers in the same surface — cost if wrong: none expected, the folders do not overlap.
- deletion record written after the delete; a failed record write fails the request (500) and clients' weekly full walk is the safety net (spec §6.6) — no transactions exist in this codebase — cost if wrong: a deleted item can linger on another device up to a week.
- promote Minor 1 (409 `current` reports metadata.version 1 when missing) and Minor 2 (exclude expectedVersion from audit changedFields) into fix round 1 — cheap, and Task 2 copies the pattern — cost if wrong: none.
- promote Task 2 Minor 1 (drop the plain-object guard, fix the mock), Minor 2 (links bulk move/tag/favorite bump metadata.version like notes bulk does — spec §6.7 says bulk ops keep bumping), Minor 3 (ignore client-sent metadata.version in links PUT merge) into fix round 1 — small and they make the version guarantee real — cost if wrong: none.
- `skip` with `updatedSince` → 400 (supersedes "ignored" in Global Constraints); docs in Task 5 say rejected — consistent rejection of mixed modes — cost if wrong: none.
- production indexes live in platform/db/database.ts createIndexes() (MongoServiceManager.createDatabaseIndexes is unused); Task 4's DeletionRecord indexes go there too (plus schema) — cost if wrong: none.
- in-flight writes vs serverTime: client-side fix — the next cursor is serverTime − 5 s without sinceId, client dedupes by id+updatedAt (spec §6.6 updated); server unchanged — cost if wrong: a few re-fetched items per sync.
- accept account-deletion removal of deletion records in Task 4 (the userDataCoverage guard requires it) — Task 5 only verifies it — cost if wrong: none.
- a `reset` record means "walk this collection fully" (deletedAt = time of the reset, not claimedAt); Task 5 docs and the client follow that — cost if wrong: none (full walk is always correct).
- promote Task 4 Minor 2 (audit scanner scope: add modules/backup and modules/search) into fix round 1 — those already hold raw handles to the four collections — cost if wrong: none.
- fix all 5 Important in one wave now (not deferred to M1d) — the delta/version guarantees are the point of this milestone — cost if wrong: more backend change in this milestone.
- folder move-items, folder delete moves, applyTags and tag delete bump updatedAt + metadata.version (pipeline, legacy 1→2), rather than a separate server change stamp — editing a note's folder via PUT already bumps updatedAt today, so this is consistent; side effect: those items move to the top of updatedAt-sorted website lists — cost if wrong: switch to a dedicated change stamp later.
- list/delta responses fill metadata.version ?? 1 (additive) and docs say so.
- TTL-expired vault items: document "expirationDate <= now ⇒ treat as deleted" for clients + note in the audit test; no record writer for TTL.
- parked for M1c (before Android relies on expectedVersion) — (1) addNoteAttachment must bump version + return it (a checked PUT from a stale device could otherwise delete a fresh attachment via reconcileNoteAttachments); (2) notes/links bulk $inc → editStamp pipeline so legacy rows advance; (3) NoteManager plain version+1 → atomic; also fix the docs claim "two contents never share a version" until (2) lands — cost if wrong: lost updates on legacy rows / fresh attachments if Android ships first.
- accepted — unchecked save response may report version one lower than stored (only ever causes a 409); first write on a link/prompt row with no metadata object is not atomic (rare).

### Deferred

- Task 1: minor (deferred): renameNoteAttachment/removeNoteAttachment change notes without bumping metadata.version (pre-existing; delta sync still sees updatedAt)
- Task 1: minor (deferred): 409s not audited (not a security event)
- Task 2: minor (deferred): no legacy-row tests for prompts/links (always had a version)
- Task 2: minor (deferred): a legacy link without stored version goes 1 via bulk $inc (no-op vs default) — links always stored a version; negligible
- Task 3: minor (deferred → Task 5 docs): document inclusive `>=` without sinceId and "continuation pages must send sinceId" in API_REFERENCE
- Task 3: minor (deferred): notesList.delta.test.ts:218-219 comment overstates the serverTime guarantee
- Task 3: minor (deferred): vault delta HTTP refusal coverage thin (shared params covered elsewhere)
- Task 3: minor (deferred → runbook/PR note): four new compound indexes build at startup on each deploy (first time)
- Task 3: minor (deferred): ObjectId regex duplicated in validation/deltaQuery.ts
- Task 4: minor (deferred): legacy reset can't be retried after a record failure (pre-existing for failed deletes too); offline devices catch it on the weekly walk
- Task 4: minor (deferred): a record written mid account-deletion can be orphaned (TTL bounds it)
- Task 4: minor (deferred): duplicate reset rows on retried key reset (harmless)
- Task 4: minor (deferred): NAMED_HANDLE guard matches only the `collectionName` identifier; add a test comment
- Task 5: minor (deferred → final wave): API_REFERENCE omits `device-revoked` socket event
- Task 5: minor (deferred → final wave): vacuous wrong-user assertion (deletions.routes.test.ts:243-245)
- Task 5: minor (deferred → final wave): 90-day boundary `<=` not pinned by a test
- Task 5: minor (deferred → final wave): reset query runs when the cursor is already expired

### Observed, not fixed (pre-existing)

- Observed (pre-existing, unrelated): AccountDeletionService "leaves another account's data alone" flakes ~1/10 under load (E11000 on emailinboxes unique index during seeding, Mongoose index-build race) — report to maintainer, not fixed here.
- Observed (pre-existing, unrelated): Mailgun retry test flakes under load (re-signs with second-resolution timestamp → replay) — report to maintainer.
