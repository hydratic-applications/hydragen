## ADDED Requirements

### Requirement: Keep long membership-only Author selections visible

Guided init MUST keep selected options visible in a long membership-only Author
selector. When the frozen choices contain only GitHub organisation memberships
without project attribution or corroborating repository context and exceed the
native selector's visible row limit, the initially selected
`Enter another author` action MUST be visible. Native
scrolling MUST keep the selected name or action visible as the user navigates.
The CLI MUST retain every candidate in its established order, followed by
`Enter another author` and `Skip`, without changing the membership-only default
to an organisation name to achieve visibility.

Accepting a name MUST show the accepted name in completed Author feedback and
preserve it as the author object's name, without renderer-added source text or
action labels. Accepting `Enter another author` MUST open the shared empty
optional Author text input without substituting any membership name.
Selection visibility and completed-value meaning MUST remain understandable
when colour is disabled.

#### Scenario: Initial custom action is visible beyond the first rows

- **WHEN** a membership-only Author selector opens with twenty distinct organisation names, more than its visible row limit
- **THEN** `Enter another author` is selected and visible before the user sends any navigation or acceptance input
- **AND** every organisation remains available in its established order, followed by the custom-entry and Skip actions
- **AND** pressing Enter opens the empty optional Author text input rather than accepting an organisation
- **AND** submitting that input empty omits author and proceeds to Description without contact prompts

#### Scenario: Moving Up shows the preceding name and its accepted feedback

- **WHEN** `Enter another author` is initially selected after twenty membership-only names and the user presses Up followed by Enter, including when both keys are already queued
- **THEN** the preceding final organisation name is visibly selected before acceptance
- **AND** completed Author feedback shows that accepted name without source summaries or action labels
- **AND** the author object's name equals that selected name and the existing unresolved-contact flow follows

#### Scenario: Long-list selection remains meaningful without colour

- **WHEN** the same membership-only selector runs with terminal colour disabled
- **THEN** its initial custom action and navigated selected name remain visible
- **AND** accepting a name shows readable completed feedback with the same name
- **AND** candidate order, default selection, contact handling, and stored author data are unchanged
