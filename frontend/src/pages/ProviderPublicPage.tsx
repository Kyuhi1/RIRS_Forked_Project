import { useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { useParams } from 'react-router-dom'
import { api, ApiError } from '../lib/api'
import { date } from '../lib/format'
import type { PublicProvider, PublicReviewPage } from '../lib/types'

const rating1 = (v: number) => v.toFixed(1).replace('.', ',')

/** US-09: public provider profile, open without login (spec 002). */
export default function ProviderPublicPage() {
  const { id = '' } = useParams()
  const [page, setPage] = useState(1)
  const profile = useQuery({ queryKey: ['public-provider', id], queryFn: () => api<PublicProvider>(`/providers/${id}`) })
  const reviews = useQuery({
    queryKey: ['public-reviews', id, page],
    queryFn: () => api<PublicReviewPage>(`/providers/${id}/reviews?page=${page}`),
    enabled: profile.isSuccess,
  })

  if (profile.isLoading) return <p>Nalagam...</p>
  if (profile.error) {
    const notFound = profile.error instanceof ApiError && profile.error.status === 404
    return <p className="card">{notFound ? 'Profil ne obstaja.' : (profile.error as Error).message}</p>
  }
  const p = profile.data!
  const r = reviews.data
  const pages = r ? Math.max(1, Math.ceil(r.total / r.page_size)) : 1

  return (
    <div className="space-y-4">
      <div className="card space-y-2">
        <h1 className="text-xl font-semibold text-sage-600">{p.business_name}</h1>
        <p className="text-sm text-slate-600">
          {p.service_city} · {p.category_names.join(', ')}
        </p>
        <p className="text-sm">
          <span aria-label={`Povprečna ocena ${rating1(p.avg_rating)}`}>★ {rating1(p.avg_rating)}</span> · {p.completed_jobs} opravljenih del
        </p>
        {p.description && <p className="whitespace-pre-line">{p.description}</p>}
      </div>

      <div className="card">
        <h2 className="mb-3 text-lg font-semibold">Ocene{r ? ` (${r.total})` : ''}</h2>
        {reviews.isLoading && <p>Nalagam...</p>}
        {r?.total === 0 && <p className="text-sm text-slate-600">Izvajalec še nima ocen.</p>}
        <ul className="divide-y divide-slate-200">
          {r?.items.map((x) => (
            <li key={x.id} className="space-y-1 py-3 text-sm">
              <p className="text-amber-500" aria-label={`Ocena ${x.rating} od 5`}>
                {'★'.repeat(x.rating)}
                <span className="text-slate-300">{'★'.repeat(5 - x.rating)}</span>
              </p>
              {x.comment && <p className="whitespace-pre-line">{x.comment}</p>}
              <p className="text-slate-500">
                {x.customer_name}, {date(x.created_at)}
              </p>
            </li>
          ))}
        </ul>
        {r && pages > 1 && (
          <div className="mt-3 flex items-center justify-between text-sm">
            <button className="btn-light" disabled={page <= 1} onClick={() => setPage(page - 1)}>Prejšnja</button>
            <span>Stran {page} od {pages}</span>
            <button className="btn-light" disabled={page >= pages} onClick={() => setPage(page + 1)}>Naslednja</button>
          </div>
        )}
      </div>
    </div>
  )
}
