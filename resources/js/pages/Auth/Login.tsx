import { Form, Head, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { LinkNotice, SocialAccounts, type Provider } from '../../components/SocialAccounts';
import { TaskIcon } from '../../components/tasks/TaskIcon';

export default function Login({ providers, linkProvider }: { providers: Provider[]; linkProvider: Provider | null }) {
    const [registering, setRegistering] = useState(false);
    const { status } = usePage<{ status?: string | null }>().props;
    const action = registering ? '/register' : '/login';
    const submitLabel = registering ? 'アカウントを作成' : 'ログイン';

    return (
        <main className="taskboard tb-auth" lang="ja">
            <Head title={registering ? '新規登録 | Taskboard' : 'ログイン | Taskboard'} />
            <div className="tb-auth-card">
                <div className="tb-brand">
                    <span className="tb-logo">
                        <TaskIcon name="stack" size={20} />
                    </span>
                    <span>Taskboard</span>
                </div>

                <h1>{registering ? '新規登録' : 'ログイン'}</h1>
                {status && (
                    <p className="tb-auth-notice" role="status">
                        {status}
                    </p>
                )}

                {linkProvider && <LinkNotice provider={linkProvider} />}
                <SocialAccounts providers={providers} />
                <Form key={action} action={action} method="post">
                    {({ errors, processing }) => (
                        <fieldset className="tb-fields" disabled={processing}>
                            <label>
                                メールアドレス
                                <input
                                    name="email"
                                    type="email"
                                    autoComplete="email"
                                    maxLength={254}
                                    aria-invalid={Boolean(errors.email)}
                                    aria-describedby={errors.email ? 'email-error' : undefined}
                                    required
                                />
                                {errors.email && (
                                    <span id="email-error" className="tb-error" role="alert">
                                        {errors.email}
                                    </span>
                                )}
                            </label>
                            <label>
                                パスワード
                                <input
                                    name="password"
                                    type="password"
                                    autoComplete={registering ? 'new-password' : 'current-password'}
                                    aria-invalid={Boolean(errors.password)}
                                    aria-describedby={errors.password ? 'password-error' : undefined}
                                    required
                                />
                                {errors.password && (
                                    <span id="password-error" className="tb-error" role="alert">
                                        {errors.password}
                                    </span>
                                )}
                            </label>
                            {registering && (
                                <label>
                                    パスワード（確認）
                                    <input
                                        name="password_confirmation"
                                        type="password"
                                        autoComplete="new-password"
                                        aria-invalid={Boolean(errors.password_confirmation)}
                                        aria-describedby={
                                            errors.password_confirmation ? 'password-confirmation-error' : undefined
                                        }
                                        required
                                    />
                                    {errors.password_confirmation && (
                                        <span id="password-confirmation-error" className="tb-error" role="alert">
                                            {errors.password_confirmation}
                                        </span>
                                    )}
                                </label>
                            )}
                            <button className="tb-primary" type="submit">
                                {processing ? '送信中…' : submitLabel}
                            </button>
                        </fieldset>
                    )}
                </Form>

                <button className="tb-auth-switch" type="button" onClick={() => setRegistering(!registering)}>
                    {registering ? 'ログインに戻る' : '新規登録する'}
                </button>

                <section className="tb-auth-guest" aria-label="ゲスト利用">
                    <Form action="/guest" method="post">
                        {({ processing }) => (
                            <button className="tb-secondary" type="submit" disabled={processing}>
                                <TaskIcon name="board" size={17} />
                                {processing ? '準備中…' : 'ゲストで試す'}
                            </button>
                        )}
                    </Form>
                    <p>サンプル付きのボードを24時間使えます。期限後は変更したデータも削除されます。</p>
                </section>
            </div>
        </main>
    );
}
