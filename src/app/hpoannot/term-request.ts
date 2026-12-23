/* A pre-filled "new issue" page on the MAxO tracker. Nothing is sent until you submit it there. */
const MAXO_ISSUES = 'https://github.com/monarch-initiative/MAxO/issues/new';

export function termRequestUrl(label: string, definition: string, parent: string, hpoTerm: string): string {
  const body = [
    `**Proposed label:** ${label}`,
    `**Definition:** ${definition || '(to be added)'}`,
    `**Suggested parent term:** ${parent || '(not sure)'}`,
    `**Needed to annotate:** ${hpoTerm}`,
  ].join('\n\n');
  const query = new URLSearchParams({ title: `New term request: ${label}`, body });
  return `${MAXO_ISSUES}?${query}`;
}
