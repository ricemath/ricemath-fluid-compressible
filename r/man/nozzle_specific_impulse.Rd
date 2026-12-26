% Made by r/tools/generate.py. Do not edit.
\name{nozzle_specific_impulse}
\alias{nozzle_specific_impulse}
\alias{nozzle_specific_impulse_f32}
\title{nozzle specific impulse}
\description{Gives the specific impulse from the thrust coefficient and the characteristic velocity.}
\usage{
nozzle_specific_impulse(thrust_coefficient, characteristic_velocity)
nozzle_specific_impulse_f32(thrust_coefficient, characteristic_velocity)
}
\arguments{
\item{thrust_coefficient}{The thrust coefficient. (no unit)}
\item{characteristic_velocity}{The characteristic velocity c*. (m/s)}
}
\value{One number: the specific impulse in seconds.}
