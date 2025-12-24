<?php

use App\Http\Controllers\Api\AuthController;
use App\Http\Controllers\Api\BookingController;
use App\Http\Controllers\Api\PhotoPackageController;
use App\Http\Controllers\Api\StudioSessionController;
use Illuminate\Support\Facades\Route;

Route::prefix('auth')->group(function () {
    Route::post('register', [AuthController::class, 'register']);
    Route::post('login', [AuthController::class, 'login']);
    Route::middleware('auth:api')->group(function () {
        Route::get('me', [AuthController::class, 'me']);
        Route::post('logout', [AuthController::class, 'logout']);
    });
});

Route::get('/packages', [PhotoPackageController::class, 'index']);
Route::get('/packages/{package:slug}', [PhotoPackageController::class, 'show']);
Route::get('/sessions', [StudioSessionController::class, 'index']);
Route::get('/sessions/{session:code}', [StudioSessionController::class, 'show']);

Route::middleware(['auth:api', 'admin'])->group(function () {
    Route::post('/packages', [PhotoPackageController::class, 'store']);
    Route::put('/packages/{package}', [PhotoPackageController::class, 'update']);
    Route::delete('/packages/{package}', [PhotoPackageController::class, 'destroy']);

    Route::post('/sessions', [StudioSessionController::class, 'store']);
    Route::put('/sessions/{session}', [StudioSessionController::class, 'update']);
    Route::delete('/sessions/{session}', [StudioSessionController::class, 'destroy']);
});

Route::middleware('auth:api')->group(function () {
    Route::get('/bookings', [BookingController::class, 'index']);
    Route::post('/bookings', [BookingController::class, 'store']);
    Route::patch('/bookings/{booking}/status', [BookingController::class, 'updateStatus']);
    Route::delete('/bookings/{booking}', [BookingController::class, 'destroy']);
});
