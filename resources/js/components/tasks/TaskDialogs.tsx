import { Form } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import type { Status, Tag, Task } from '../../types/task';
import { TaskIcon } from './TaskIcon';
import { columns, priorities } from './taskBoard';

export type TaskEditorState = { task: Task } | { status: Status };

export function TaskEditor({
    editor,
    tags,
    activeTagId,
    onClose,
    onCreated,
}: {
    editor: TaskEditorState;
    tags: Tag[];
    activeTagId?: number;
    onClose: () => void;
    onCreated: (tagIds: number[]) => void;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    const [confirmDelete, setConfirmDelete] = useState(false);
    const task = 'task' in editor ? editor.task : null;
    const [selectedTags, setSelectedTags] = useState(() => {
        if (task) return task.tags.map((tag) => tag.id);
        return activeTagId === undefined ? [] : [activeTagId];
    });
    const status = 'status' in editor ? editor.status : editor.task.status;
    const action = task ? `/tasks/${task.id}` : '/tasks';

    useEffect(() => {
        dialog.current?.showModal();
    }, []);

    return (
        <dialog
            className="tb-dialog"
            ref={dialog}
            aria-labelledby="task-editor-title"
            onCancel={(event) => {
                event.preventDefault();
                onClose();
            }}
        >
            <header className="tb-dialog-heading">
                <h2 id="task-editor-title">
                    {confirmDelete ? 'タスクを削除しますか？' : task ? 'タスクを編集' : 'タスクを追加'}
                </h2>
                <button className="tb-icon-button" type="button" aria-label="閉じる" onClick={onClose}>
                    <TaskIcon name="close" />
                </button>
            </header>
            {confirmDelete ? (
                <Form
                    action={action}
                    method="delete"
                    options={{ preserveScroll: true }}
                    onSuccess={onClose}
                    disableWhileProcessing
                >
                    {({ processing }) => (
                        <>
                            <p className="tb-delete-message">「{task?.title}」をボードから削除します。</p>
                            <footer className="tb-dialog-footer">
                                <button className="tb-secondary" type="button" onClick={() => setConfirmDelete(false)}>
                                    戻る
                                </button>
                                <button className="tb-danger" type="submit">
                                    {processing ? '削除中…' : '削除する'}
                                </button>
                            </footer>
                        </>
                    )}
                </Form>
            ) : (
                <Form
                    action={action}
                    method={task ? 'patch' : 'post'}
                    options={{ preserveScroll: true }}
                    disableWhileProcessing
                    onSuccess={() => {
                        if (!task) onCreated(selectedTags);
                        onClose();
                    }}
                    transform={(data) => ({
                        ...data,
                        due_on: data.due_on || null,
                        description: data.description || null,
                        tag_ids: selectedTags,
                    })}
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="tb-fields">
                                <label>
                                    タスク名
                                    <input
                                        name="title"
                                        defaultValue={task?.title}
                                        placeholder="例：公開前に表示を確認する"
                                        required
                                        maxLength={120}
                                        aria-invalid={Boolean(errors.title)}
                                        aria-describedby={errors.title ? 'error-title' : undefined}
                                    />
                                </label>
                                <FieldError name="title" message={errors.title} />
                                <label>
                                    説明
                                    <textarea
                                        name="description"
                                        defaultValue={task?.description ?? ''}
                                        rows={3}
                                        maxLength={1200}
                                        aria-invalid={Boolean(errors.description)}
                                        aria-describedby={errors.description ? 'error-description' : undefined}
                                    />
                                </label>
                                <FieldError name="description" message={errors.description} />
                                <div className="tb-field-row">
                                    <label>
                                        状態
                                        <span className="tb-select">
                                            <select
                                                name="status"
                                                defaultValue={status}
                                                aria-invalid={Boolean(errors.status)}
                                                aria-describedby={errors.status ? 'error-status' : undefined}
                                            >
                                                {columns.map((column) => (
                                                    <option key={column.id} value={column.id}>
                                                        {column.label}
                                                    </option>
                                                ))}
                                            </select>
                                            <TaskIcon name="chevron" size={15} />
                                        </span>
                                        <FieldError name="status" message={errors.status} />
                                    </label>
                                    <label>
                                        優先度
                                        <span className="tb-select">
                                            <select
                                                name="priority"
                                                defaultValue={task?.priority ?? 'medium'}
                                                aria-invalid={Boolean(errors.priority)}
                                                aria-describedby={errors.priority ? 'error-priority' : undefined}
                                            >
                                                {Object.entries(priorities).map(([value, label]) => (
                                                    <option key={value} value={value}>
                                                        {label}
                                                    </option>
                                                ))}
                                            </select>
                                            <TaskIcon name="chevron" size={15} />
                                        </span>
                                        <FieldError name="priority" message={errors.priority} />
                                    </label>
                                </div>
                                <label>
                                    期限
                                    <input
                                        name="due_on"
                                        type="date"
                                        defaultValue={task?.due_on ?? ''}
                                        aria-invalid={Boolean(errors.due_on)}
                                        aria-describedby={errors.due_on ? 'error-due_on' : undefined}
                                    />
                                </label>
                                <FieldError name="due_on" message={errors.due_on} />
                                <fieldset
                                    className="tb-tag-picker"
                                    aria-describedby={tags.length ? undefined : 'task-tag-hint'}
                                >
                                    <legend>タグ</legend>
                                    {tags.length ? (
                                        <div className="tb-tag-options">
                                            {tags.map((tag) => (
                                                <label key={tag.id} className="tb-tag-option">
                                                    <input
                                                        type="checkbox"
                                                        checked={selectedTags.includes(tag.id)}
                                                        onChange={(event) => {
                                                            const checked = event.target.checked;
                                                            setSelectedTags((selected) =>
                                                                checked
                                                                    ? [...selected, tag.id]
                                                                    : selected.filter((id) => id !== tag.id),
                                                            );
                                                        }}
                                                    />
                                                    <span>{tag.name}</span>
                                                </label>
                                            ))}
                                        </div>
                                    ) : (
                                        <p id="task-tag-hint">サイドバーの「＋」からタグを作成できます。</p>
                                    )}
                                    <FieldError
                                        name="tag_ids"
                                        message={
                                            errors.tag_ids ??
                                            Object.entries(errors).find(([key]) => key.startsWith('tag_ids.'))?.[1]
                                        }
                                    />
                                </fieldset>
                            </div>
                            <footer className="tb-dialog-footer">
                                {task && (
                                    <button className="tb-delete" type="button" onClick={() => setConfirmDelete(true)}>
                                        削除
                                    </button>
                                )}
                                <button className="tb-secondary" type="button" onClick={onClose}>
                                    キャンセル
                                </button>
                                <button className="tb-primary" type="submit">
                                    {processing ? '保存中…' : task ? '保存' : '追加'}
                                </button>
                            </footer>
                        </>
                    )}
                </Form>
            )}
        </dialog>
    );
}

export function TagEditor({ onClose }: { onClose: () => void }) {
    const dialog = useRef<HTMLDialogElement>(null);
    useEffect(() => {
        dialog.current?.showModal();
    }, []);

    return (
        <dialog
            className="tb-dialog tb-tag-dialog"
            ref={dialog}
            aria-labelledby="tag-editor-title"
            onCancel={(event) => {
                event.preventDefault();
                onClose();
            }}
        >
            <header className="tb-dialog-heading">
                <h2 id="tag-editor-title">タグを作成</h2>
                <button className="tb-icon-button" type="button" aria-label="閉じる" onClick={onClose}>
                    <TaskIcon name="close" />
                </button>
            </header>
            <Form
                action="/tags"
                method="post"
                options={{ preserveScroll: true }}
                disableWhileProcessing
                onSuccess={onClose}
            >
                {({ errors, processing }) => (
                    <>
                        <div className="tb-fields">
                            <label>
                                タグ名
                                <input
                                    name="name"
                                    placeholder="例：デザイン"
                                    required
                                    maxLength={30}
                                    aria-invalid={Boolean(errors.name)}
                                    aria-describedby={errors.name ? 'error-name' : undefined}
                                />
                            </label>
                            <FieldError name="name" message={errors.name} />
                        </div>
                        <footer className="tb-dialog-footer">
                            <button className="tb-secondary" type="button" onClick={onClose}>
                                キャンセル
                            </button>
                            <button className="tb-primary" type="submit">
                                {processing ? '作成中…' : '作成'}
                            </button>
                        </footer>
                    </>
                )}
            </Form>
        </dialog>
    );
}

function FieldError({ name, message }: { name: string; message?: string }) {
    return message ? (
        <span className="tb-error" id={`error-${name}`} role="alert">
            {message}
        </span>
    ) : null;
}
