use symbiotd::destinations::{Table,Observation,Signals};
#[test]fn close_totals_do_not_invent_another_connection_or_a_new_destination(){
 let mut table=Table::default();assert!(!table.add_bytes("203.0.113.9",100,200));
 table.observe(Observation{ip:"203.0.113.9",now:"2026-10-19T12:00:00Z",bytes_out:0,bytes_in:0,country:None,city:None,asn:None,as_org:None,program:None,domain:None,signals:Signals::default()});
 assert!(table.add_bytes("203.0.113.9",100,200));let record=table.get("203.0.113.9").unwrap();assert_eq!(record.times_seen,1);assert_eq!(record.bytes_out,100);assert_eq!(record.bytes_in,200);
}
