import { Form, Head } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

type Status = 'todo' | 'doing' | 'done';
type Priority = 'high' | 'medium' | 'low';
type Filter = 'all' | 'overdue' | 'done';
type Task = {
    id: number;
    title: string;
    description: string | null;
    status: Status;
    priority: Priority;
    due_on: string | null;
};
type Editor = { task: Task } | { status: Status };
type IconName = 'board' | 'clock' | 'check' | 'plus' | 'search' | 'calendar' | 'edit' | 'close' | 'chevron' | 'stack';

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
    stack: 'm12 3 10 5-10 5L2 8l10-5Zm-9 9 9 4.5 9-4.5M3 16l9 4.5 9-4.5',
};

const columns = [
    { id: 'todo', label: '未着手', next: 'doing', action: '着手' },
    { id: 'doing', label: '進行中', next: 'done', action: '完了' },
    { id: 'done', label: '完了', next: 'doing', action: '再開' },
] as const;
const priorities = { high: '高', medium: '中', low: '低' };
const filters = [
    { id: 'all', label: 'すべてのタスク', title: 'タスクボード', icon: 'board' },
    { id: 'overdue', label: '期限切れ', title: '期限切れのタスク', icon: 'clock' },
    { id: 'done', label: '完了済み', title: '完了済みのタスク', icon: 'check' },
] as const;
const dateFormat = new Intl.DateTimeFormat('ja-JP', { month: 'short', day: 'numeric', timeZone: 'UTC' });
const dateWithYear = new Intl.DateTimeFormat('ja-JP', { year: 'numeric', month: 'short', day: 'numeric', timeZone: 'UTC' });

function Icon({ name, size = 18 }: { name: IconName; size?: number }) {
    return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7"
            strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
            <path d={icons[name]} />
        </svg>
    );
}

function isOverdue(task: Task, today: string) {
    return task.status !== 'done' && task.due_on !== null && task.due_on < today;
}

function dateLabel(date: string, today: string) {
    const formatter = date.slice(0, 4) === today.slice(0, 4) ? dateFormat : dateWithYear;
    return formatter.format(new Date(date + 'T00:00:00Z'));
}

export default function Index({ tasks, today }: { tasks: Task[]; today: string }) {
    const [filter, setFilter] = useState<Filter>('all');
    const [query, setQuery] = useState('');
    const [priority, setPriority] = useState<Priority | ''>('');
    const [editor, setEditor] = useState<Editor | null>(null);

    const counts = {
        all: tasks.length,
        overdue: tasks.filter((task) => isOverdue(task, today)).length,
        done: tasks.filter((task) => task.status === 'done').length,
    };
    const progress = counts.all ? Math.round((100 * counts.done) / counts.all) : 0;
    const heading = filters.find((item) => item.id === filter)?.title;
    const term = query.trim().normalize('NFKC').toLocaleLowerCase('ja-JP');
    const visible = tasks.filter((task) => {
        if (filter === 'overdue' && !isOverdue(task, today)) return false;
        if (filter === 'done' && task.status !== 'done') return false;
        if (priority && task.priority !== priority) return false;

        return [task.title, task.description].some(
            (value) => value?.normalize('NFKC').toLocaleLowerCase('ja-JP').includes(term),
        );
    });
    const visibleColumns = columns.filter((column) => {
        if (filter === 'done') return column.id === 'done';
        if (filter === 'overdue') return column.id !== 'done';
        return true;
    });

    return (
        <div className="taskboard" lang="ja">
            <Head title="Taskboard" />
            <aside className="tb-sidebar">
                <div className="tb-brand">
                    <span className="tb-logo"><Icon name="stack" size={20} /></span>
                    <span>Taskboard</span>
                </div>
                <nav className="tb-navigation" aria-label="タスクの表示切り替え">
                    {filters.map((item) => (
                        <button key={item.id} type="button" aria-pressed={filter === item.id}
                            onClick={() => setFilter(item.id)}>
                            <Icon name={item.icon} />
                            <span>{item.label}</span>
                            <small>{counts[item.id]}</small>
                        </button>
                    ))}
                </nav>
                <div className="tb-sidebar-date">
                    <Icon name="calendar" size={16} />
                    <time dateTime={today}>{dateLabel(today, today)}</time>
                </div>
            </aside>

            <main className="tb-main">
                <header className="tb-heading">
                    <h1>{heading}</h1>
                    <button className="tb-primary" type="button" onClick={() => setEditor({ status: 'todo' })}>
                        <Icon name="plus" /> タスクを追加
                    </button>
                </header>

                <section className="tb-overview" aria-label="全体の進捗">
                    <div className="tb-overview-progress">
                        <div className="tb-progress-caption">
                            <div><span className="tb-overview-label">完了率</span><strong>{progress}<span>%</span></strong></div>
                            <span>{counts.done} / {counts.all} 件完了</span>
                        </div>
                        <progress aria-label="タスクの完了率" max={100} value={progress} />
                    </div>
                    <div className="tb-overview-stat">
                        <span className="tb-stat-icon"><Icon name="board" /></span>
                        <div><span className="tb-overview-label">進行中</span><strong>{tasks.filter((task) => task.status === 'doing').length}</strong></div>
                    </div>
                    <div className="tb-overview-stat">
                        <span className="tb-stat-icon tb-alert"><Icon name="clock" /></span>
                        <div><span className="tb-overview-label">期限切れ</span><strong>{counts.overdue}</strong></div>
                    </div>
                </section>

                <section aria-label="タスク一覧">
                    <div className="tb-toolbar">
                        <span className="tb-results" aria-live="polite">{visible.length} 件のタスク</span>
                        <label className="tb-search">
                            <Icon name="search" size={17} />
                            <input type="search" value={query} placeholder="タスクを検索" aria-label="タスクを検索"
                                onChange={(event) => setQuery(event.target.value)} />
                        </label>
                        <label className="tb-select">
                            <select aria-label="優先度で絞り込む" value={priority}
                                onChange={(event) => setPriority(event.target.value as Priority | '')}>
                                <option value="">すべての優先度</option>
                                {Object.entries(priorities).map(([value, label]) => <option key={value} value={value}>優先度：{label}</option>)}
                            </select>
                            <Icon name="chevron" size={15} />
                        </label>
                    </div>

                    <div className="tb-columns" data-columns={visibleColumns.length}>
                        {visibleColumns.map((column) => {
                            const items = visible.filter((task) => task.status === column.id);
                            return (
                                <section className="tb-column" key={column.id} aria-labelledby={`column-${column.id}`}>
                                    <header className="tb-column-heading">
                                        <span className="tb-dot" data-status={column.id} />
                                        <h2 id={`column-${column.id}`}>{column.label}</h2>
                                        <span className="tb-count">{items.length}</span>
                                        {filter === 'all' && (
                                            <button className="tb-icon-button" type="button" aria-label={`${column.label}にタスクを追加`}
                                                onClick={() => setEditor({ status: column.id })}>
                                                <Icon name="plus" />
                                            </button>
                                        )}
                                    </header>
                                    {items.length === 0 && <p className="tb-empty">{term || priority ? '一致するタスクはありません' : 'タスクはありません'}</p>}
                                    {items.map((task) => (
                                        <TaskCard key={task.id} task={task} today={today} onEdit={() => setEditor({ task })} />
                                    ))}
                                </section>
                            );
                        })}
                    </div>
                </section>
            </main>

            {editor && (
                <TaskEditor editor={editor} onClose={() => setEditor(null)} onCreated={() => {
                    setFilter('all');
                    setQuery('');
                    setPriority('');
                }} />
            )}
        </div>
    );
}

function TaskCard({ task, today, onEdit }: { task: Task; today: string; onEdit: () => void }) {
    const column = columns.find((item) => item.id === task.status)!;
    const overdue = isOverdue(task, today);

    return (
        <article className="tb-card">
            <div className="tb-card-top">
                <span className="tb-priority" data-priority={task.priority}>優先度 {priorities[task.priority]}</span>
                <button className="tb-icon-button" type="button" onClick={onEdit} aria-label={`${task.title}を編集`}>
                    <Icon name="edit" size={16} />
                </button>
            </div>
            <h3>{task.title}</h3>
            {task.description && <p>{task.description}</p>}
            <div className="tb-card-footer">
                {task.due_on ? (
                    <span className="tb-due" data-overdue={overdue}>
                        <Icon name="calendar" size={15} />
                        <time dateTime={task.due_on}>{dateLabel(task.due_on, today)}</time>
                        {overdue && <span>期限切れ</span>}
                    </span>
                ) : <span className="tb-due">期限なし</span>}
                <Form action={`/tasks/${task.id}`} method="patch" options={{ preserveScroll: true }}
                    transform={() => ({ status: column.next })} disableWhileProcessing>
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

function TaskEditor({ editor, onClose, onCreated }: { editor: Editor; onClose: () => void; onCreated: () => void }) {
    const dialog = useRef<HTMLDialogElement>(null);
    const [confirmDelete, setConfirmDelete] = useState(false);
    const task = 'task' in editor ? editor.task : null;
    const status = 'status' in editor ? editor.status : editor.task.status;
    const action = task ? `/tasks/${task.id}` : '/tasks';

    useEffect(() => {
        dialog.current?.showModal();
    }, []);

    return (
        <dialog className="tb-dialog" ref={dialog} aria-labelledby="task-editor-title"
            onCancel={(event) => { event.preventDefault(); onClose(); }}>
            <header className="tb-dialog-heading">
                <h2 id="task-editor-title">{confirmDelete ? 'タスクを削除しますか？' : task ? 'タスクを編集' : 'タスクを追加'}</h2>
                <button className="tb-icon-button" type="button" aria-label="閉じる" onClick={onClose}><Icon name="close" /></button>
            </header>
            {confirmDelete ? (
                <Form action={action} method="delete" options={{ preserveScroll: true }} onSuccess={onClose} disableWhileProcessing>
                    {({ processing }) => (
                        <>
                            <p className="tb-delete-message">「{task?.title}」をボードから削除します。</p>
                            <footer className="tb-dialog-footer">
                                <button className="tb-secondary" type="button" onClick={() => setConfirmDelete(false)}>戻る</button>
                                <button className="tb-danger" type="submit">{processing ? '削除中…' : '削除する'}</button>
                            </footer>
                        </>
                    )}
                </Form>
            ) : (
                <Form action={action} method={task ? 'patch' : 'post'} options={{ preserveScroll: true }}
                    disableWhileProcessing onSuccess={() => {
                        if (!task) onCreated();
                        onClose();
                    }}
                    transform={(data) => ({ ...data, due_on: data.due_on || null, description: data.description || null })}>
                    {({ errors, processing }) => (
                        <>
                            <div className="tb-fields">
                                <label>タスク名
                                    <input name="title" defaultValue={task?.title} placeholder="例：公開前に表示を確認する" required maxLength={120}
                                        aria-invalid={Boolean(errors.title)} aria-describedby={errors.title ? 'error-title' : undefined} />
                                </label>
                                <FieldError name="title" message={errors.title} />
                                <label>説明
                                    <textarea name="description" defaultValue={task?.description ?? ''} rows={3} maxLength={1200}
                                        aria-invalid={Boolean(errors.description)} aria-describedby={errors.description ? 'error-description' : undefined} />
                                </label>
                                <FieldError name="description" message={errors.description} />
                                <div className="tb-field-row">
                                    <label>状態
                                        <span className="tb-select">
                                            <select name="status" defaultValue={status} aria-invalid={Boolean(errors.status)} aria-describedby={errors.status ? 'error-status' : undefined}>
                                                {columns.map((column) => <option key={column.id} value={column.id}>{column.label}</option>)}
                                            </select>
                                            <Icon name="chevron" size={15} />
                                        </span>
                                        <FieldError name="status" message={errors.status} />
                                    </label>
                                    <label>優先度
                                        <span className="tb-select">
                                            <select name="priority" defaultValue={task?.priority ?? 'medium'} aria-invalid={Boolean(errors.priority)} aria-describedby={errors.priority ? 'error-priority' : undefined}>
                                                {Object.entries(priorities).map(([value, label]) => <option key={value} value={value}>{label}</option>)}
                                            </select>
                                            <Icon name="chevron" size={15} />
                                        </span>
                                        <FieldError name="priority" message={errors.priority} />
                                    </label>
                                </div>
                                <label>期限
                                    <input name="due_on" type="date" defaultValue={task?.due_on ?? ''} aria-invalid={Boolean(errors.due_on)}
                                        aria-describedby={errors.due_on ? 'error-due_on' : undefined} />
                                </label>
                                <FieldError name="due_on" message={errors.due_on} />
                            </div>
                            <footer className="tb-dialog-footer">
                                {task && <button className="tb-delete" type="button" onClick={() => setConfirmDelete(true)}>削除</button>}
                                <button className="tb-secondary" type="button" onClick={onClose}>キャンセル</button>
                                <button className="tb-primary" type="submit">{processing ? '保存中…' : task ? '保存' : '追加'}</button>
                            </footer>
                        </>
                    )}
                </Form>
            )}
        </dialog>
    );
}

function FieldError({ name, message }: { name: string; message?: string }) {
    return message ? <span className="tb-error" id={`error-${name}`} role="alert">{message}</span> : null;
}
