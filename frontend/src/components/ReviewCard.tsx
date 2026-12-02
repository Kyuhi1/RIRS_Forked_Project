import { date } from '../lib/format'
import type { Review } from '../lib/types'

interface Props {
  review: Review
  /** shown only when the backend says the review can still be edited (spec 001, AC5) */
  onEdit?: () => void
}

export default function ReviewCard({ review, onEdit }: Props) {
  return (
    <div className="space-y-2 text-sm">
      <p className="text-lg text-amber-500" aria-label={`Ocena ${review.rating} od 5`}>
        {'★'.repeat(review.rating)}
        <span className="text-slate-300">{'★'.repeat(5 - review.rating)}</span>
      </p>
      {review.comment && <p className="whitespace-pre-line">{review.comment}</p>}
      <p className="text-slate-500">Oddano {date(review.created_at)}</p>
      {review.can_edit && onEdit && (
        <div className="flex items-center gap-3">
          <button className="btn-light" onClick={onEdit}>Uredi</button>
          <span className="text-slate-500">Urejanje je mogoče do {date(review.editable_until)}.</span>
        </div>
      )}
    </div>
  )
}
