ALTER TABLE public.clients
ADD COLUMN IF NOT EXISTS time_tracking_invoice_format text NOT NULL DEFAULT 'fixed_total'
CHECK (time_tracking_invoice_format IN ('fixed_total', 'hours_rate'));
