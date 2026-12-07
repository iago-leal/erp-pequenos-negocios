import { Link, usePoll } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { cents, chargeMethods, plans } from '../../lib/format';
import { button, card } from '../../lib/ui';
import type { SubscriptionCharge } from '../../types';

function CopyButton({ text }: { text: string }) {
    const [copied, setCopied] = useState(false);

    return (
        <button
            type="button"
            className={button.secondary}
            onClick={() => {
                void navigator.clipboard.writeText(text).then(() => setCopied(true));
            }}
        >
            {copied ? 'Copiado' : 'Copiar'}
        </button>
    );
}

function qrcodeSource(qrcode: string): string {
    return qrcode.startsWith('data:') || qrcode.startsWith('http') ? qrcode : `data:image/png;base64,${qrcode}`;
}

export default function BillingCharge({ charge }: { charge: SubscriptionCharge }) {
    const pending = charge.status === 'pending';
    const { stop } = usePoll(5000, { only: ['charge'] }, { autoStart: pending });

    useEffect(() => {
        if (!pending) {
            stop();
        }
    }, [pending, stop]);

    return (
        <AppLayout title="Pagamento da assinatura">
            <PageHeader
                title="Pagamento da assinatura"
                description={`${plans[charge.plan]} · ${chargeMethods[charge.method]} · ${cents(charge.amount_cents)}`}
            />

            <section className={`${card} p-6`}>
                {charge.status === 'paid' && (
                    <div className="space-y-4">
                        <p className="text-lg font-semibold text-emerald-800">Pagamento confirmado. Obrigado!</p>
                        <p className="text-sm text-zinc-600">
                            O acesso da empresa já foi estendido por {charge.months === 12 ? '12 meses' : '1 mês'}.
                        </p>
                        <Link href="/assinatura" className={button.primary}>
                            Ver a assinatura
                        </Link>
                    </div>
                )}

                {charge.status === 'failed' && (
                    <div className="space-y-4">
                        <p className="text-lg font-semibold text-zinc-800">Este pagamento não foi concluído.</p>
                        <p className="text-sm text-zinc-600">
                            O código expirou, o boleto venceu ou a operadora recusou. Nada foi cobrado.
                        </p>
                        <Link href="/assinatura" className={button.primary}>
                            Tentar de novo
                        </Link>
                    </div>
                )}

                {pending && charge.method === 'pix' && charge.pix_emv && (
                    <div className="grid gap-6 sm:grid-cols-[auto_1fr]">
                        {charge.pix_qrcode && (
                            <img
                                src={qrcodeSource(charge.pix_qrcode)}
                                alt="QR Code do Pix"
                                className="h-56 w-56 rounded-md border border-zinc-200"
                            />
                        )}
                        <div className="space-y-3">
                            <p className="text-sm text-zinc-600">
                                Abra o aplicativo do banco, escolha pagar com Pix e leia o QR Code, ou use o código
                                abaixo no Pix copia e cola.
                            </p>
                            <textarea
                                readOnly
                                value={charge.pix_emv}
                                rows={4}
                                className="block w-full rounded-md border border-zinc-300 bg-zinc-50 p-3 font-mono text-xs"
                            />
                            <CopyButton text={charge.pix_emv} />
                        </div>
                    </div>
                )}

                {pending && charge.method === 'boleto' && charge.boleto_url && (
                    <div className="space-y-3">
                        <p className="text-sm text-zinc-600">
                            Pague o boleto até o vencimento. A confirmação leva até 3 dias úteis.
                        </p>
                        {charge.boleto_line && (
                            <div className="flex flex-wrap items-center gap-3">
                                <code className="rounded-md bg-zinc-50 px-3 py-2 text-sm">{charge.boleto_line}</code>
                                <CopyButton text={charge.boleto_line} />
                            </div>
                        )}
                        <a href={charge.boleto_url} target="_blank" rel="noreferrer" className={button.primary}>
                            Abrir o boleto
                        </a>
                    </div>
                )}

                {pending && charge.method === 'card' && (
                    <p className="text-sm text-zinc-600">A operadora do cartão ainda está analisando o pagamento.</p>
                )}

                {pending && (
                    <p className="mt-6 text-xs text-zinc-500">
                        Esta página se atualiza sozinha. Você também pode fechá-la: o acesso é liberado assim que a
                        Appmax confirmar o pagamento.
                    </p>
                )}
            </section>
        </AppLayout>
    );
}
