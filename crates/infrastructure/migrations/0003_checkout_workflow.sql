ALTER TABLE orders ADD COLUMN order_notes TEXT;

ALTER TABLE orders DROP CONSTRAINT orders_status_check;
UPDATE orders SET status = 'pending_payment' WHERE status = 'pending';
ALTER TABLE orders ADD CONSTRAINT orders_status_check CHECK (status IN ('pending_payment', 'confirmed', 'processing', 'shipped', 'completed', 'cancelled'));

ALTER TABLE order_status_history DROP CONSTRAINT order_status_history_new_status_check;
UPDATE order_status_history SET new_status = 'pending_payment' WHERE new_status = 'pending';
ALTER TABLE order_status_history ADD CONSTRAINT order_status_history_new_status_check CHECK (new_status IN ('pending_payment', 'confirmed', 'processing', 'shipped', 'completed', 'cancelled'));

CREATE INDEX orders_payment_deadline_idx ON orders (payment_deadline) WHERE status = 'pending_payment';
