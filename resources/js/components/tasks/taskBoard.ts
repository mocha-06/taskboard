import type { Task } from '../../types/task';

export const columns = [
    { id: 'todo', label: '未着手', next: 'doing', action: '着手' },
    { id: 'doing', label: '進行中', next: 'done', action: '完了' },
    { id: 'done', label: '完了', next: 'doing', action: '再開' },
] as const;
export const priorities = { high: '高', medium: '中', low: '低' };

const dateFormat = new Intl.DateTimeFormat('ja-JP', { month: 'short', day: 'numeric', timeZone: 'UTC' });
const dateWithYear = new Intl.DateTimeFormat('ja-JP', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    timeZone: 'UTC',
});

export function isOverdue(task: Task, today: string) {
    return task.status !== 'done' && task.due_on !== null && task.due_on < today;
}

export function dateLabel(date: string, today: string) {
    const formatter = date.slice(0, 4) === today.slice(0, 4) ? dateFormat : dateWithYear;
    return formatter.format(new Date(date + 'T00:00:00Z'));
}
