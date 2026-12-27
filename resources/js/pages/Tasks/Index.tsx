import { Form, Head } from '@inertiajs/react';
import { useState } from 'react';

import { TaskCard } from '../../components/tasks/TaskCard';
import { TagEditor, TaskEditor, type TaskEditorState } from '../../components/tasks/TaskDialogs';
import { SocialAccounts, type Provider } from '../../components/SocialAccounts';
import { TaskIcon } from '../../components/tasks/TaskIcon';
import { columns, dateLabel, isOverdue, priorities } from '../../components/tasks/taskBoard';
import type { Priority, Tag, Task } from '../../types/task';

type Filter = 'all' | 'overdue' | 'done';

const filters = [
    { id: 'all', label: 'すべてのタスク', title: 'タスクボード', icon: 'board' },
    { id: 'overdue', label: '期限切れ', title: '期限切れのタスク', icon: 'clock' },
    { id: 'done', label: '完了済み', title: '完了済みのタスク', icon: 'check' },
] as const;

export default function Index({
    tasks,
    tags,
    today,
    account,
    status,
}: {
    tasks: Task[];
    tags: Tag[];
    today: string;
    account: { email: string | null; guest: boolean; providers: Provider[]; linked: Provider[] };
    status?: string | null;
}) {
    const [filter, setFilter] = useState<Filter>('all');
    const [query, setQuery] = useState('');
    const [priority, setPriority] = useState<Priority | ''>('');
    const [editor, setEditor] = useState<TaskEditorState | null>(null);
    const [tagId, setTagId] = useState<number | null>(null);
    const [creatingTag, setCreatingTag] = useState(false);

    const activeTag = tags.find((tag) => tag.id === tagId);
    const taggedTasks = activeTag ? tasks.filter((task) => task.tags.some((tag) => tag.id === activeTag.id)) : tasks;

    const counts = {
        all: taggedTasks.length,
        overdue: taggedTasks.filter((task) => isOverdue(task, today)).length,
        done: taggedTasks.filter((task) => task.status === 'done').length,
    };
    const progress = counts.all ? Math.round((100 * counts.done) / counts.all) : 0;
    const heading = filters.find((item) => item.id === filter)?.title;
    const term = query.trim().normalize('NFKC').toLocaleLowerCase('ja-JP');
    const visible = taggedTasks.filter((task) => {
        if (filter === 'overdue' && !isOverdue(task, today)) return false;
        if (filter === 'done' && task.status !== 'done') return false;
        if (priority && task.priority !== priority) return false;

        return [task.title, task.description].some((value) =>
            value?.normalize('NFKC').toLocaleLowerCase('ja-JP').includes(term),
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
                    <span className="tb-logo">
                        <TaskIcon name="stack" size={20} />
                    </span>
                    <span>Taskboard</span>
                </div>
                <nav className="tb-navigation" aria-label="タスクの表示切り替え">
                    {filters.map((item) => (
                        <button
                            key={item.id}
                            type="button"
                            aria-pressed={filter === item.id}
                            onClick={() => setFilter(item.id)}
                        >
                            <TaskIcon name={item.icon} />
                            <span>{item.label}</span>
                            <small>{counts[item.id]}</small>
                        </button>
                    ))}
                </nav>
                <section className="tb-tag-sidebar" aria-labelledby="tags-heading">
                    <header>
                        <h2 id="tags-heading">タグ</h2>
                        <button
                            className="tb-icon-button"
                            type="button"
                            aria-label="タグを作成"
                            onClick={() => setCreatingTag(true)}
                        >
                            <TaskIcon name="plus" />
                        </button>
                    </header>
                    <div className="tb-select">
                        <select
                            aria-label="タグで絞り込む"
                            value={activeTag?.id ?? ''}
                            onChange={(event) => setTagId(event.target.value ? Number(event.target.value) : null)}
                        >
                            <option value="">すべてのタグ</option>
                            {tags.map((tag) => (
                                <option key={tag.id} value={tag.id}>
                                    {tag.name}
                                </option>
                            ))}
                        </select>
                        <TaskIcon name="chevron" size={15} />
                    </div>
                </section>
                <div className="tb-sidebar-footer">
                    <div className="tb-sidebar-account">
                        <p>{account.guest ? 'ゲスト' : account.email}</p>
                        {account.guest && <small>有効期間は開始から24時間</small>}
                        {status && (
                            <p role="status" className="tb-auth-notice">
                                {status}
                            </p>
                        )}
                        <SocialAccounts providers={account.providers} linked={account.linked} />
                        <Form action="/logout" method="post">
                            {({ processing }) => (
                                <button className="tb-secondary" type="submit" disabled={processing}>
                                    ログアウト
                                </button>
                            )}
                        </Form>
                    </div>
                    <div className="tb-sidebar-date">
                        <TaskIcon name="calendar" size={16} />
                        <time dateTime={today}>{dateLabel(today, today)}</time>
                    </div>
                </div>
            </aside>

            <main className="tb-main">
                <header className="tb-heading">
                    <div className="tb-heading-title">
                        <h1>{heading}</h1>
                        {activeTag && (
                            <button
                                className="tb-tag"
                                type="button"
                                aria-label={`「${activeTag.name}」の絞り込みを解除`}
                                onClick={() => setTagId(null)}
                            >
                                <TaskIcon name="tag" size={15} /> <span>{activeTag.name}</span>{' '}
                                <TaskIcon name="close" size={13} />
                            </button>
                        )}
                    </div>
                    <button className="tb-primary" type="button" onClick={() => setEditor({ status: 'todo' })}>
                        <TaskIcon name="plus" /> タスクを追加
                    </button>
                </header>

                <section className="tb-overview" aria-label={activeTag ? `「${activeTag.name}」の進捗` : '全体の進捗'}>
                    <div className="tb-overview-progress">
                        <div className="tb-progress-caption">
                            <div>
                                <span className="tb-overview-label">完了率</span>
                                <strong>
                                    {progress}
                                    <span>%</span>
                                </strong>
                            </div>
                            <span>
                                {counts.done} / {counts.all} 件完了
                            </span>
                        </div>
                        <progress aria-label="タスクの完了率" max={100} value={progress} />
                    </div>
                    <div className="tb-overview-stat">
                        <span className="tb-stat-icon">
                            <TaskIcon name="board" />
                        </span>
                        <div>
                            <span className="tb-overview-label">進行中</span>
                            <strong>{taggedTasks.filter((task) => task.status === 'doing').length}</strong>
                        </div>
                    </div>
                    <div className="tb-overview-stat">
                        <span className="tb-stat-icon tb-alert">
                            <TaskIcon name="clock" />
                        </span>
                        <div>
                            <span className="tb-overview-label">期限切れ</span>
                            <strong>{counts.overdue}</strong>
                        </div>
                    </div>
                </section>

                <section aria-label="タスク一覧">
                    <div className="tb-toolbar">
                        <span className="tb-results" aria-live="polite">
                            {visible.length} 件のタスク
                        </span>
                        <label className="tb-search">
                            <TaskIcon name="search" size={17} />
                            <input
                                type="search"
                                value={query}
                                placeholder="タスクを検索"
                                aria-label="タスクを検索"
                                onChange={(event) => setQuery(event.target.value)}
                            />
                        </label>
                        <label className="tb-select">
                            <select
                                aria-label="優先度で絞り込む"
                                value={priority}
                                onChange={(event) => setPriority(event.target.value as Priority | '')}
                            >
                                <option value="">すべての優先度</option>
                                {Object.entries(priorities).map(([value, label]) => (
                                    <option key={value} value={value}>
                                        優先度：{label}
                                    </option>
                                ))}
                            </select>
                            <TaskIcon name="chevron" size={15} />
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
                                            <button
                                                className="tb-icon-button"
                                                type="button"
                                                aria-label={`${column.label}にタスクを追加`}
                                                onClick={() => setEditor({ status: column.id })}
                                            >
                                                <TaskIcon name="plus" />
                                            </button>
                                        )}
                                    </header>
                                    {items.length === 0 && (
                                        <p className="tb-empty">
                                            {term || priority ? '一致するタスクはありません' : 'タスクはありません'}
                                        </p>
                                    )}
                                    {items.map((task) => (
                                        <TaskCard
                                            key={task.id}
                                            task={task}
                                            today={today}
                                            activeTagId={activeTag?.id}
                                            onSelectTag={setTagId}
                                            onEdit={() => setEditor({ task })}
                                        />
                                    ))}
                                </section>
                            );
                        })}
                    </div>
                </section>
            </main>

            {editor && (
                <TaskEditor
                    editor={editor}
                    tags={tags}
                    activeTagId={activeTag?.id}
                    onClose={() => setEditor(null)}
                    onCreated={(selectedTags) => {
                        setFilter('all');
                        setQuery('');
                        setPriority('');
                        if (activeTag && !selectedTags.includes(activeTag.id)) setTagId(null);
                    }}
                />
            )}
            {creatingTag && <TagEditor onClose={() => setCreatingTag(false)} />}
        </div>
    );
}
