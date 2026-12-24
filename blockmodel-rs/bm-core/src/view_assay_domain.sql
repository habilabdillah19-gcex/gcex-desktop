CREATE VIEW IF NOT EXISTS assay_domain AS
       SELECT a.*, (SELECT f.domain FROM flag_domain f WHERE f.hole_id=a.hole_id AND f.dari<=(a.dari+a.sampai)/2.0
                    AND (a.dari+a.sampai)/2.0<f.sampai LIMIT 1) AS domain
       FROM assay a