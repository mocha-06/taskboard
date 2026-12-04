export type Status = 'todo' | 'doing' | 'done';
export type Priority = 'high' | 'medium' | 'low';
export type Tag = { id: number; name: string };
export type Task = {
    id: number;
    title: string;
    description: string | null;
    status: Status;
    priority: Priority;
    due_on: string | null;
    tags: Tag[];
};
