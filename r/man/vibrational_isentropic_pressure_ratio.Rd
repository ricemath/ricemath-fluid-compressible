% Made by r/tools/generate.py. Do not edit.
\name{vibrational_isentropic_pressure_ratio}
\alias{vibrational_isentropic_pressure_ratio}
\alias{vibrational_isentropic_pressure_ratio_f32}
\title{vibrational isentropic pressure ratio}
\description{Tells you how pressure changes between a hot gas at rest and the moving gas while allowing molecular vibration.}
\usage{
vibrational_isentropic_pressure_ratio(gamma, theta_v, total_temperature, temperature)
vibrational_isentropic_pressure_ratio_f32(gamma, theta_v, total_temperature, temperature)
}
\arguments{
\item{gamma}{the ratio of specific heats, finite and above 1}
\item{theta_v}{the vibrational temperature in kelvin}
\item{total_temperature}{the total temperature in kelvin}
\item{temperature}{the static temperature in kelvin}
}
\value{A number.}
