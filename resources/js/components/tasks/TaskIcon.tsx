type IconName =
    | 'board'
    | 'clock'
    | 'check'
    | 'plus'
    | 'search'
    | 'calendar'
    | 'edit'
    | 'close'
    | 'chevron'
    | 'stack'
    | 'tag';

const icons: Record<IconName, string> = {
    board: 'M3 5h18v14H3zM9 5v14m6-14v14',
    clock: 'M12 8v4l3 2m6-2a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z',
    check: 'm5 12 4 4L19 6',
    plus: 'M12 5v14M5 12h14',
    search: 'M21 21l-4.3-4.3M19 11a8 8 0 1 1-16 0 8 8 0 0 1 16 0Z',
    calendar: 'M5 5h14a2 2 0 0 1 2 2v12H3V7a2 2 0 0 1 2-2Zm-2 5h18M8 3v4m8-4v4',
    edit: 'm15 5 4 4M4 20l4.5-1 12-12-3.5-3.5-12 12L4 20Z',
    close: 'm6 6 12 12M18 6 6 18',
    chevron: 'm6 9 6 6 6-6',
    tag: 'M3 4h8l10 10-7 7L3 10V4Zm4 4h.01',
    stack: 'm12 3 10 5-10 5L2 8l10-5Zm-9 9 9 4.5 9-4.5M3 16l9 4.5 9-4.5',
};

export function TaskIcon({ name, size = 18 }: { name: IconName; size?: number }) {
    return (
        <svg
            width={size}
            height={size}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.7"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
        >
            <path d={icons[name]} />
        </svg>
    );
}
