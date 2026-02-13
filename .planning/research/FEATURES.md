# Feature Research: Desktop Monitoring/Notification Apps

**Domain:** Desktop monitoring applications with notification systems
**Researched:** 2026-02-13
**Confidence:** HIGH

## Feature Landscape

### Table Stakes (Users Expect These)

Features users assume exist. Missing these = product feels incomplete.

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Background monitoring service | Core purpose of the app; must work when window closed | MEDIUM | Requires system tray integration; use Rust async runtime (tokio) for scheduling |
| Desktop notifications | Users need to know when monitored data changes | LOW | Use Tauri's notification plugin or native OS APIs; support Windows, macOS, Linux |
| System tray integration | Standard for background apps; users expect minimize-to-tray | LOW | Tauri v2 has built-in tray-icon support; provide context menu (Open, Pause, Quit) |
| Settings persistence | Users expect preferences to survive app restarts | LOW | Tauri Store plugin or preferences crate; auto-save on change |
| Multiple data views (table/card) | Different users prefer different data densities | MEDIUM | Table for dense data comparison; cards for visual scanning |
| Start/pause monitoring toggle | Users need control over when monitoring is active | LOW | Clear visual state in UI; persists across sessions |
| Import/export data | Users need to migrate favorites/settings between devices | LOW | JSON is standard; validate schema on import |
| Status indicators | Users need to know if monitoring is working | LOW | Visual badge/indicator: green=active, yellow=checking, red=error |

### Differentiators (Competitive Advantage)

Features that set the product apart. Not required, but valuable.

| Feature | Value Proposition | Complexity | Notes |
|---------|-------------------|------------|-------|
| Smart notification batching | Avoid notification fatigue; group rapid changes | MEDIUM | Batch notifications within X minutes; show count badge |
| Quiet hours / Do Not Disturb | Respect user focus time; configurable schedules | MEDIUM | Time-based rules; integrate with OS DND when possible |
| Timeline view of changes | See change history visually; identify patterns | MEDIUM | Horizontal timeline with change markers; filter by vessel |
| Data freshness indicators | Know when data was last updated | LOW | Relative timestamps ("2 min ago"); color coding for stale data |
| Customizable check intervals | Different vessels may need different check frequencies | LOW | Per-vessel override of global interval |
| Visual change highlighting | Quickly spot what changed between checks | MEDIUM | Diff view; highlight new/modified/cancelled entries |
| Offline mode indicator | Know when monitoring can't reach the source | LOW | Visual indicator when network unavailable; queue checks |
| Keyboard shortcuts | Power users appreciate quick actions | LOW | Ctrl+Shift+M minimize to tray; Ctrl+, for settings |

### Anti-Features (Commonly Requested, Often Problematic)

Features that seem good but create problems.

| Feature | Why Requested | Why Problematic | Alternative |
|---------|---------------|-----------------|-------------|
| Real-time continuous monitoring | Users think they need instant updates | Excessive resource usage; API rate limits; unnecessary for vessel schedules (which don't change second-to-second) | 5-minute interval is standard; allow 1-min minimum for specific use cases |
| Auto-start on boot without asking | Convenience | Violates user consent; surprise resource usage; startup time impact | Prompt user on first run; explicit opt-in in settings |
| Sound notifications for every change | Users want to be alerted audibly | Notification fatigue; disruptions in shared spaces; violates quiet hours by default | Silent notifications by default; optional sound with explicit opt-in |
| Email/SMS notifications | Reach users everywhere | Adds external dependencies; spam risk; requires auth infrastructure | Desktop notifications are sufficient for this use case |
| Built-in browser for viewing source | "One app does everything" | Increases bundle size; security liability; maintenance burden | Open external browser with URL; focus on data presentation |
| Complex filtering/query language | Power user feature | Adds UI complexity; learning curve; most users won't use it | Simple filters (vessel name, date range); advanced in search box |

## Feature Dependencies

```
[Background Monitoring]
    └──requires──> [System Tray Integration]
                        └──requires──> [Settings Persistence]

[Notifications]
    └──requires──> [Background Monitoring]
    └──enhances──> [Quiet Hours / Do Not Disturb]
    └──enhances──> [Smart Notification Batching]

[Timeline View]
    └──requires──> [Change Detection]
                        └──requires──> [Background Monitoring]

[Multiple Data Views]
    └──requires──> [Data Persistence]
                        └──requires──> [Settings Persistence]

[Import/Export]
    └──requires──> [Settings Persistence]
    └──conflicts──> [Real-time Sync] (not implementing)
```

### Dependency Notes

- **Background Monitoring requires System Tray:** Without tray integration, closing the window would stop monitoring, breaking user expectations for background apps.

- **Notifications depend on Background Monitoring:** Notifications only make sense if there's something monitoring for changes.

- **Quiet Hours enhance Notifications:** Requires notification system to check "should I show this?" before displaying.

- **Timeline View requires Change Detection:** Need to store and diff data to show what changed over time.

- **Multiple Views require Data Persistence:** View preferences must be saved and restored.

- **Import/Export conflicts with Real-time Sync:** These are mutually exclusive data portability strategies; we're choosing explicit import/export.

## MVP Definition

### Launch With (v1)

Minimum viable product — what's needed to validate the concept.

- [ ] **Background monitoring service** — Core value proposition; the app is useless without it
- [ ] **Desktop notifications** — Primary user touchpoint when changes occur
- [ ] **System tray integration** — Essential for background app UX; minimize to tray, not close
- [ ] **Table view of schedules** — Primary data presentation; familiar format for schedule data
- [ ] **Settings persistence** — Required for storing favorites and preferences
- [ ] **Import existing favorites** — Migration path from existing Python bot
- [ ] **Start/pause toggle** — Basic user control over monitoring

### Add After Validation (v1.x)

Features to add once core is working.

- [ ] **Card view alternative** — Trigger: Users request more visual/dense view
- [ ] **Quiet hours configuration** — Trigger: Users complain about notification timing
- [ ] **Timeline view** — Trigger: Users want to see change history
- [ ] **Data freshness indicators** — Trigger: Users unsure if data is current
- [ ] **Keyboard shortcuts** — Trigger: Power user feedback

### Future Consideration (v2+)

Features to defer until product-market fit is established.

- [ ] **Smart notification batching** — Defer: Can be emulated with quiet hours initially
- [ ] **Per-vessel check intervals** — Defer: Global interval sufficient for MVP
- [ ] **Visual change highlighting** — Defer: Raw data sufficient initially
- [ ] **Offline queue** — Defer: Assume always-online for initial users

## Feature Prioritization Matrix

| Feature | User Value | Implementation Cost | Priority |
|---------|------------|---------------------|----------|
| Background monitoring | HIGH | MEDIUM | P1 |
| Desktop notifications | HIGH | LOW | P1 |
| System tray integration | HIGH | LOW | P1 |
| Table view | HIGH | LOW | P1 |
| Settings persistence | HIGH | LOW | P1 |
| Import favorites | MEDIUM | LOW | P1 |
| Start/pause toggle | MEDIUM | LOW | P1 |
| Card view | MEDIUM | LOW | P2 |
| Status indicators | MEDIUM | LOW | P2 |
| Quiet hours | MEDIUM | MEDIUM | P2 |
| Timeline view | MEDIUM | MEDIUM | P2 |
| Data freshness indicators | LOW | LOW | P2 |
| Keyboard shortcuts | LOW | LOW | P3 |
| Smart notification batching | MEDIUM | MEDIUM | P3 |
| Per-vessel intervals | LOW | LOW | P3 |
| Visual change highlighting | MEDIUM | MEDIUM | P3 |
| Offline mode indicator | LOW | LOW | P3 |

**Priority key:**
- P1: Must have for launch
- P2: Should have, add when possible
- P3: Nice to have, future consideration

## Competitor Feature Analysis

| Feature | Time Tracking Apps | Monitoring Dashboards | Our Approach |
|---------|-------------------|----------------------|--------------|
| Background monitoring | Passive tracking | Active polling | Active polling with user control |
| Notification strategy | Summary emails | Real-time alerts | Real-time with quiet hours |
| Data presentation | Timesheets/lists | Charts/metrics | Tables + cards for schedules |
| System tray | Common | Less common | Essential for background mode |
| Settings | Simple preferences | Complex configs | Simple with sensible defaults |
| Offline handling | Queue locally | Show error state | Retry with visual indicator |

## Domain-Specific Considerations

### Vessel Schedule Monitoring

**Key insight:** Vessel schedules change infrequently but unpredictably. Unlike stock prices (continuous) or social media (high volume), shipping schedules might change hours or days apart, but when they do, the change is important.

**Implications:**
- 5-minute polling is appropriate (not too aggressive, not too slow)
- Every detected change is significant (no "noise" to filter)
- Historical timeline valuable (track schedule shifts)
- Users likely check the app proactively, not wait for notifications

### Notification Timing Best Practices

Per modern notification UX guidelines:

1. **Urgency levels:** Vessel schedule changes are "normal" urgency — not critical (don't interrupt focus), not low (user needs to know)
2. **Quiet hours:** Respect 10pm-8am local time by default unless user opts out
3. **Batching window:** If multiple vessels change in <5 minutes, send one notification with count
4. **Action buttons:** "View Changes" button in notification to open app directly

## Sources

- Microsoft Windows Notification Guidelines (2025): https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/toast-ux-guidance
- Desktop Notifications Specification (freedesktop.org, 2024): https://specifications.freedesktop.org/notification/1.3
- Tauri v2 Documentation: System Tray & Store plugins (2025): https://tauri.app/plugin/store
- "Design Guidelines For Better Notifications UX" — Smashing Magazine (2025): https://smashingmagazine.com/2025/07/design-guidelines-better-notifications-ux
- "Patterns for background apps using system tray" — Software Engineering Stack Exchange
- "Understanding the System Tray: From Concept to Tauri v2" — Medium (2025)
- Time Tracking App feature analysis: Hubstaff, Toggl, Tivazo (2025-2026)

---
*Feature research for: Desktop vessel schedule monitoring app*
*Researched: 2026-02-13*
