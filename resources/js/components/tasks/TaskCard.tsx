import { Form } from '@inertiajs/react';

import type { Task } from '../../types/task';
import { TaskIcon } from './TaskIcon';
import { columns, dateLabel, isOverdue, priorities } from './taskBoard';

export function TaskCard({
    task,
    today,
    activeTagId,
    onSelectTag,
    onEdit,
}: {
    task: Task;
    today: string;
    activeTagId?: number;
    onSelectTag: (tagId: number) => void;
    onEdit: () => void;
}) {
    const column = columns.find((item) => item.id === task.status)!;
    const overdue = isOverdue(task, today);

    return (
        <article className="tb-card">
            <div className="tb-card-top">
                <span className="tb-priority" data-priority={task.priority}>
                    優先度 {priorities[task.priority]}
                </span>
                <button className="tb-icon-button" type="button" onClick={onEdit} aria-label={`${task.title}を編集`}>
                    <TaskIcon name="edit" size={16} />
                </button>
            </div>
            <h3>{task.title}</h3>
            {task.description && <p>{task.description}</p>}
            {task.tags.length > 0 && (
                <ul className="tb-card-tags" aria-label="タグ">
                    {task.tags.map((tag) => (
                        <li key={tag.id}>
                            <button
                                className="tb-tag"
                                type="button"
                                aria-pressed={tag.id === activeTagId}
                                aria-label={`「${tag.name}」で絞り込む`}
                                onClick={() => onSelectTag(tag.id)}
                            >
                                <TaskIcon name="tag" size={13} /> <span>{tag.name}</span>
                            </button>
                        </li>
                    ))}
                </ul>
            )}
            <div className="tb-card-footer">
                {task.due_on ? (
                    <span className="tb-due" data-overdue={overdue}>
                        <TaskIcon name="calendar" size={15} />
                        <time dateTime={task.due_on}>{dateLabel(task.due_on, today)}</time>
                        {overdue && <span>期限切れ</span>}
                    </span>
                ) : (
                    <span className="tb-due">期限なし</span>
                )}
                <Form
                    action={`/tasks/${task.id}`}
                    method="patch"
                    options={{ preserveScroll: true }}
                    transform={() => ({ status: column.next })}
                    disableWhileProcessing
                >
                    {({ processing }) => (
                        <button className="tb-move" type="submit" aria-label={`${task.title}を${column.action}`}>
                            {processing ? '保存中…' : column.action}
                        </button>
                    )}
                </Form>
            </div>
        </article>
    );
}
