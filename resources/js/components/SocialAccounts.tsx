import { Form } from '@inertiajs/react';

const labels = { google: 'Google', github: 'GitHub' };
export type Provider = keyof typeof labels;

export function SocialAccounts({ providers, linked }: { providers: Provider[]; linked?: Provider[] }) {
    if (!providers.length) return null;
    return (
        <section className="tb-social" aria-label={linked ? 'ログイン方法の連携' : '外部アカウントでログイン'}>
            {linked && <small>同じメールアドレスのアカウントを連携できます。</small>}
            {providers.map((provider) =>
                linked?.includes(provider) ? (
                    <span key={provider}>{labels[provider]} 連携済み</span>
                ) : (
                    <Form key={provider} action={`/auth/${provider}/${linked ? 'link' : 'redirect'}`} method="post">
                        {({ processing }) => (
                            <button className="tb-secondary" type="submit" disabled={processing}>
                                {labels[provider]}
                                {linked ? 'と連携' : 'で続ける'}
                            </button>
                        )}
                    </Form>
                ),
            )}
            {!linked && <small>初回はアカウントを作成します。登録済みの方はログイン後に連携できます。</small>}
        </section>
    );
}
