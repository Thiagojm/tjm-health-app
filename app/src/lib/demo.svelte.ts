// Whether the open record is the fictitious demo (roadmap phase 2 spec §4.4).
// The Shell sets it; components that would touch the user's own app state
// (prompt badges) read it.
export const demo = $state({ active: false });
