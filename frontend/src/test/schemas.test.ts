import { jobSchema } from '../pages/NewJobPage'
import { quoteSchema } from '../components/QuoteForm'
import { reviewSchema } from '../components/ReviewForm'

const job = {
  category_id: 'c1',
  title: 'Pušča pipa',
  description: 'V kuhinji pušča pipa že nekaj dni.',
  city: 'Maribor',
  postal_code: '2000',
}

describe('US-02 obrazec za povpraševanje', () => {
  it('sprejme pravilne podatke', () => {
    expect(jobSchema.safeParse(job).success).toBe(true)
  })
  it('preveri dolžine in poštno številko', () => {
    expect(jobSchema.safeParse({ ...job, title: 'Pipa' }).success).toBe(false)
    expect(jobSchema.safeParse({ ...job, description: 'kratko' }).success).toBe(false)
    expect(jobSchema.safeParse({ ...job, postal_code: '200' }).success).toBe(false)
  })
  it('budget_min mora biti manjši ali enak budget_max', () => {
    const r = jobSchema.safeParse({ ...job, budget_min: '100', budget_max: '50' })
    expect(r.success).toBe(false)
    expect(r.error?.issues[0].path).toEqual(['budget_max'])
    expect(jobSchema.safeParse({ ...job, budget_min: '50', budget_max: '50' }).success).toBe(true)
    expect(jobSchema.safeParse({ ...job, budget_min: '', budget_max: '' }).success).toBe(true)
  })
})

describe('US-04 obrazec za ponudbo', () => {
  const ok = { price: '60', estimated_hours: '1', earliest_start: '2999-01-01' }
  it('preveri meje', () => {
    expect(quoteSchema.safeParse(ok).success).toBe(true)
    expect(quoteSchema.safeParse({ ...ok, price: '0' }).success).toBe(false)
    expect(quoteSchema.safeParse({ ...ok, price: '100000.01' }).success).toBe(false)
    expect(quoteSchema.safeParse({ ...ok, estimated_hours: '0.4' }).success).toBe(false)
    expect(quoteSchema.safeParse({ ...ok, estimated_hours: '201' }).success).toBe(false)
    expect(quoteSchema.safeParse({ ...ok, earliest_start: '2000-01-01' }).success).toBe(false)
  })
})

describe('US-07 obrazec za oceno', () => {
  it('ocena je celo število od 1 do 5', () => {
    expect(reviewSchema.safeParse({ rating: '1' }).success).toBe(true)
    expect(reviewSchema.safeParse({ rating: '5', comment: '' }).success).toBe(true)
    for (const bad of [undefined, '0', '6', '4.5']) {
      expect(reviewSchema.safeParse({ rating: bad }).success).toBe(false)
    }
  })
  it('komentar ima največ 1000 znakov', () => {
    expect(reviewSchema.safeParse({ rating: '4', comment: 'č'.repeat(1000) }).success).toBe(true)
    expect(reviewSchema.safeParse({ rating: '4', comment: 'č'.repeat(1001) }).success).toBe(false)
    expect(reviewSchema.safeParse({ rating: '4', comment: `  ${'a'.repeat(1000)}  ` }).success).toBe(true)
  })
})
