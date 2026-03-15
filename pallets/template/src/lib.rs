//! # Template Pallet
//!
//! A pallet with minimal functionality to help developers understand the essential components of
//! writing a FRAME pallet. It is typically used in beginner tutorials or in Polkadot SDK template
//! as a starting point for creating a new pallet and **not meant to be used in production**.
//!
//! ## Overview
//!
//! This template pallet contains basic examples of:
//! - declaring a storage item that stores a single block-number
//! - declaring and using events
//! - declaring and using errors
//! - a dispatchable function that allows a user to set a new value to storage and emits an event
//!   upon success
//! - another dispatchable function that causes a custom error to be thrown
//!
//! Each pallet section is annotated with an attribute using the `#[pallet::...]` procedural macro.
//! This macro generates the necessary code for a pallet to be aggregated into a FRAME runtime.
//!
//! To get started with pallet development, consider using this tutorial:
//!
//! <https://paritytech.github.io/polkadot-sdk/master/polkadot_sdk_docs/guides/your_first_pallet/index.html>
//!
//! And reading the main documentation of the `frame` crate:
//!
//! <https://paritytech.github.io/polkadot-sdk/master/polkadot_sdk_docs/polkadot_sdk/frame_runtime/index.html>
//!
//! And looking at the frame [`kitchen-sink`](https://paritytech.github.io/polkadot-sdk/master/pallet_example_kitchensink/index.html)
//! pallet, a showcase of all pallet macros.
//!
//! ### Pallet Sections
//!
//! The pallet sections in this template are:
//!
//! - A **configuration trait** that defines the types and parameters which the pallet depends on
//!   (denoted by the `#[pallet::config]` attribute). See: [`Config`].
//! - A **means to store pallet-specific data** (denoted by the `#[pallet::storage]` attribute).
//!   See: [`storage_types`].
//! - A **declaration of the events** this pallet emits (denoted by the `#[pallet::event]`
//!   attribute). See: [`Event`].
//! - A **declaration of the errors** that this pallet can throw (denoted by the `#[pallet::error]`
//!   attribute). See: [`Error`].
//! - A **set of dispatchable functions** that define the pallet's functionality (denoted by the
//!   `#[pallet::call]` attribute). See: [`dispatchables`].
//!
//! Run `cargo doc --package pallet-template --open` to view this pallet's documentation.

#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[cfg(test)]
mod mock;

#[cfg(test)]
mod tests;

pub mod weights;

#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;

// <https://paritytech.github.io/polkadot-sdk/master/polkadot_sdk_docs/polkadot_sdk/frame_runtime/index.html>
// <https://paritytech.github.io/polkadot-sdk/master/polkadot_sdk_docs/guides/your_first_pallet/index.html>
//
// To see a full list of `pallet` macros and their use cases, see:
// <https://paritytech.github.io/polkadot-sdk/master/pallet_example_kitchensink/index.html>
// <https://paritytech.github.io/polkadot-sdk/master/frame_support/pallet_macros/index.html>
#[frame::pallet]
pub mod pallet {
	use frame::prelude::*;
	use pallet_timestamp;

	/// Configure the pallet by specifying the parameters and types on which it depends.
	#[pallet::config]
	pub trait Config: frame_system::Config + pallet_timestamp::Config{
		type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
		type WeightInfo: crate::weights::WeightInfo; 

		#[pallet::constant]
		type MaxActivityNameLen: Get<u32>;

		#[pallet::constant]
		type MaxRecordsPerActivity: Get<u32>;

	} 

	#[pallet::pallet]
	pub struct Pallet<T>(_);

	/// A struct to store a single block-number. Has all the right derives to store it in storage.
	/// <https://paritytech.github.io/polkadot-sdk/master/polkadot_sdk_docs/reference_docs/frame_storage_derives/index.html>
	#[derive(Encode,Decode,MaxEncodedLen,TypeInfo,CloneNoBound,PartialEqNoBound)]
	#[scale_info(skip_type_params(T))]
	pub struct AuditRecord<T: Config>{
		pub activity_name: BoundedVec<u8, T::MaxActivityNameLen>,
		pub quantity: u32,
		pub block_number: BlockNumberFor<T>,
		pub timestamp: u64,
		pub hash: [u8; 32],
	}

	/// The pallet's storage items.
	/// <https://paritytech.github.io/polkadot-sdk/master/polkadot_sdk_docs/guides/your_first_pallet/index.html#storage>
	/// <https://paritytech.github.io/polkadot-sdk/master/frame_support/pallet_macros/attr.storage.html>
	

	//key -> (accountId,activity_name)
	#[pallet::storage]
	pub type UserActivityHistory<T:Config> =  StorageDoubleMap<
		_,
		Blake2_128Concat, T::AccountId, //User
		Blake2_128Concat, 
		BoundedVec<u8, T::MaxActivityNameLen>, //activity name
		BoundedVec<AuditRecord<T>,T::MaxRecordsPerActivity>,
		ValueQuery,
	>;


	//Hash -> (AccountId,activity_name,record_index)
	//anyone can verify a specific record by hash
	#[pallet::storage]
	pub type HashIndex<T:Config> = StorageMap<
		_,
		Blake2_128Concat,
		[u8;32],
		(T::AccountId, BoundedVec<u8 ,T::MaxActivityNameLen>, u32),
		OptionQuery,
	>;

	//acuthorized backend submitters whom can submit proofs
	#[pallet::storage]
	pub type AuthorizedSubmitters<T: Config> = StorageMap<
		_,
		Blake2_128Concat,
		T::AccountId,
		bool,
		ValueQuery,
	>;

	

	/// Pallets use events to inform users when important changes are made.
	/// <https://paritytech.github.io/polkadot-sdk/master/polkadot_sdk_docs/guides/your_first_pallet/index.html#event-and-error>
	#[pallet::event]
	#[pallet::generate_deposit(pub(super) fn deposit_event)]
	pub enum Event<T: Config> {
		/// We usually use passive tense for events.
		AuditProofsSubmitted {
			hash: [u8; 32],
			activity_name: BoundedVec<u8 ,T::MaxActivityNameLen>,
			quantity: u32,
			block_number:BlockNumberFor<T>,
			who:T::AccountId,
		},
		SubmitterAuthorized { account: T::AccountId},
		SubmitterRevoked { account: T::AccountId},
	}

	/// Errors inform users that something went wrong.

	/// <https://paritytech.github.io/polkadot-sdk/master/polkadot_sdk_docs/guides/your_first_pallet/index.html#event-and-error>
	#[pallet::error]
	pub enum Error<T> {
		/// Error names should be descriptive.
		ProofAlreadyExists,
		/// Errors should have helpful documentation associated with them.
		Unauthorized,
		HistoryFull,
	}

	#[pallet::hooks]
	impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {}

	/// Dispatchable functions allows users to interact with the pallet and invoke state changes.
	/// These functions materialize as "extrinsics", which are often compared to transactions.
	/// Dispatchable functions must be annotated with a weight and must return a DispatchResult.
	/// <https://paritytech.github.io/polkadot-sdk/master/polkadot_sdk_docs/guides/your_first_pallet/index.html#dispatchables>
	#[pallet::call]
	impl<T: Config> Pallet<T> {
		#[pallet::call_index(0)]
		#[pallet::weight(Weight::from_parts(10_000,0) + T::DbWeight::get().reads_writes(2,2))]

		pub fn submit_audit_proof(
			origin: OriginFor<T>,
			hash: [u8; 32],
			activity_name: BoundedVec<u8, T::MaxActivityNameLen>,
			quantity: u32,
		) -> DispatchResultWithPostInfo {
			let who = ensure_signed(origin)?;

			//checks authorized calls
			ensure!(
				AuthorizedSubmitters::<T>::get(&who),
				Error::<T>::Unauthorized
			);

			//rejects duplicates

			ensure!(
				!HashIndex::<T>::contains_key(&hash),
				Error::<T>::ProofAlreadyExists
			);

			//get current block,timestamp
			let block_number = <frame_system::Pallet<T>>::block_number();
			let timestamp: u64 = <pallet_timestamp::Pallet<T>>::get()
				.try_into()
				.unwrap_or(0u64);

			// Build the record
			let record = AuditRecord {
				activity_name: activity_name.clone(),
				quantity,
				block_number,
				timestamp,
				hash,
			};

			 // Append to user's activity history
			 UserActivityHistory::<T>::try_mutate(
				&who,
				&activity_name,
				|history| -> Result<(), Error<T>> {
					history.try_push(record).map_err(|_| Error::<T>::HistoryFull)
				},
			)?;

			// Store hash index - record index is current length - 1
			let index = UserActivityHistory::<T>::get(&who, &activity_name).len() as u32 - 1;
			HashIndex::<T>::insert(&hash, (who.clone(), activity_name.clone(), index));
	
			// Emit event
			Self::deposit_event(Event::AuditProofsSubmitted {
				hash,
				activity_name,
				quantity,
				block_number,
				who,
			});
	
			Ok(().into())


		}

		// Called by sudo/admin to authorize a backend account
		#[pallet::call_index(1)]
		#[pallet::weight(Weight::from_parts(10_000, 0) + T::DbWeight::get().writes(1))]
		pub fn authorize_submitter(
			origin: OriginFor<T>,
			account: T::AccountId,
		) -> DispatchResultWithPostInfo {
			ensure_root(origin)?;
	
			AuthorizedSubmitters::<T>::insert(&account, true);
			Self::deposit_event(Event::SubmitterAuthorized { account });
	
			Ok(().into())
		}

		 // Called by sudo/admin to revoke a backend account
		 #[pallet::call_index(2)]
		 #[pallet::weight(Weight::from_parts(10_000, 0) + T::DbWeight::get().writes(1))]
		 pub fn revoke_submitter(
			 origin: OriginFor<T>,
			 account: T::AccountId,
		 ) -> DispatchResultWithPostInfo {
			 ensure_root(origin)?;
	 
			 AuthorizedSubmitters::<T>::remove(&account);
			 Self::deposit_event(Event::SubmitterRevoked { account });
	 
			 Ok(().into())
		 }

	}
}
