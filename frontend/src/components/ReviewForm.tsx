import { useState } from 'react'
import { useForm } from 'react-hook-form'
import { zodResolver } from '@hookform/resolvers/zod'
import { z } from 'zod'
import { api } from '../lib/api'
import { applyServerError } from '../lib/forms'
import type { Review } from '../lib/types'

// same limits as backend reviews::validate (spec 001, rules 4 and 5)
export const reviewSchema = z.object({
  // radio inputs give a string, so the input is '1' to '5' and the output a number
  rating: z.string({ message: 'Izberite oceno.' }).regex(/^[1-5]$/, 'Izberite oceno.').transform(Number),
  comment: z.string().trim().max(1000, 'Komentar ima lahko največ 1000 znakov.').optional(),
})
type Form = z.input<typeof reviewSchema>
type Data = z.output<typeof reviewSchema>

interface Props {
  jobId: string
  existing?: Review | null
  onSaved: (review: Review) => void
  onCancel?: () => void
}

export default function ReviewForm({ jobId, existing, onSaved, onCancel }: Props) {
  const [error, setError] = useState<string | null>(null)
  const { register, handleSubmit, formState, setError: setFieldError } = useForm<Form, unknown, Data>({
    resolver: zodResolver(reviewSchema),
    defaultValues: existing ? { rating: String(existing.rating), comment: existing.comment ?? '' } : undefined,
  })
  const err = formState.errors

  const onSubmit = async (data: Data) => {
    setError(null)
    try {
      const saved = existing
        ? await api<Review>(`/reviews/${existing.id}`, { method: 'PUT', body: data })
        : await api<Review>(`/job-requests/${jobId}/review`, { method: 'POST', body: data })
      onSaved(saved)
    } catch (e) {
      setError(applyServerError(e, setFieldError, ['rating', 'comment']))
    }
  }

  return (
    <form onSubmit={handleSubmit(onSubmit)} className="space-y-4" noValidate>
      <fieldset>
        <legend className="label">Ocena mojstra *</legend>
        <div className="flex gap-3">
          {[1, 2, 3, 4, 5].map((n) => (
            <label key={n} className="flex items-center gap-1 text-sm">
              <input type="radio" value={n} {...register('rating')} />
              <span aria-hidden="true">{'★'.repeat(n)}</span>
              <span className="sr-only">{n} od 5</span>
            </label>
          ))}
        </div>
        {err.rating && <p className="error">{err.rating.message}</p>}
      </fieldset>
      <div>
        <label className="label" htmlFor="comment">Komentar</label>
        <textarea id="comment" rows={4} className="input" {...register('comment')} />
        <p className="text-xs text-slate-500">Neobvezno, največ 1000 znakov. Oceno lahko popravite 7 dni po oddaji.</p>
        {err.comment && <p className="error">{err.comment.message}</p>}
      </div>
      {error && <p className="error" role="alert">{error}</p>}
      <div className="flex justify-end gap-3">
        {onCancel && (
          <button type="button" className="btn-light" onClick={onCancel}>Prekliči</button>
        )}
        <button className="btn" disabled={formState.isSubmitting}>{existing ? 'Shrani oceno' : 'Oddaj oceno'}</button>
      </div>
    </form>
  )
}
